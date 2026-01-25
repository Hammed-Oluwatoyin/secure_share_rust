use std::{fs, path::PathBuf, sync::Arc};

use axum::{body::Body, extract::Multipart, http::{Response, StatusCode}, response::IntoResponse, routing::post, Extension, Json, Router};
use chrono::{DateTime, Utc};
use rsa::{pkcs1::{DecodeRsaPrivateKey, DecodeRsaPublicKey}, RsaPrivateKey, RsaPublicKey};
use validator::Validate;
use base64::{engine::general_purpose::STANDARD, Engine};

use crate::{db::{FileShareService, FileRepository, UserRepository, SharedLinkRepository}, dtos::{FileUploadDtos, Response as ResponseDto, RetrieveFileDto}, error::HttpError, middleware::JWTAuthMiddeware, utils::{decrypt::decrypt_file, encrypt::encrypt_file, password}, AppState};

pub fn file_handler() -> Router {
    Router::new()
    .route("/upload", post(upload_file))
    .route("/retrieve", post(retrieve_file))
}

pub async fn upload_file(
    Extension(app_state): Extension<Arc<AppState>>,
    Extension(user): Extension<JWTAuthMiddeware>,
    mut multipart: Multipart
) -> Result<impl IntoResponse, HttpError> {

    println!("📤 Upload started for user: {:?}", user.user.email);

    let mut file_data = Vec::new();
    let mut file_name = String::new();
    let mut file_size: i64 = 0;
    let mut form_data = FileUploadDtos {
        recipient_email: String::new(),
        password: String::new(),
        expiration_date: String::new(),
    };

    // Parse multipart fields
    while let Some(field) = multipart.next_field()
        .await
        .map_err(|e| {
            eprintln!("❌ Multipart error: {}", e);
            HttpError::bad_request(format!("Failed to read multipart field: {}", e))
        })? 
    {
        let name = field.name()
            .ok_or_else(|| HttpError::bad_request("Field name is missing".to_string()))?
            .to_string();

        println!("📥 Processing field: {}", name);

        match name.as_str() {
            "fileUpload" => {
                file_name = field.file_name()
                    .unwrap_or("unknown_file")
                    .to_string();
                
                file_data = field.bytes()
                    .await
                    .map_err(|e| {
                        eprintln!("❌ File read error: {}", e);
                        HttpError::bad_request(format!("Failed to read file data: {}", e))
                    })?
                    .to_vec();
                
                file_size = file_data.len() as i64;
                
                println!("📁 File: {} ({} bytes)", file_name, file_size);
                
                if file_size == 0 {
                    return Err(HttpError::bad_request("File cannot be empty".to_string()));
                }
            },
            "recipient_email" => {
                form_data.recipient_email = field.text()
                    .await
                    .map_err(|e| HttpError::bad_request(format!("Failed to read recipient_email: {}", e)))?;
                println!("📧 Recipient: {}", form_data.recipient_email);
            },
            "password" => {
                form_data.password = field.text()
                    .await
                    .map_err(|e| HttpError::bad_request(format!("Failed to read password: {}", e)))?;
                println!("🔑 Password received (length: {})", form_data.password.len());
            },
            "expiration_date" => {
                form_data.expiration_date = field.text()
                    .await
                    .map_err(|e| HttpError::bad_request(format!("Failed to read expiration_date: {}", e)))?;
                println!("📅 Expiration: {}", form_data.expiration_date);
            },
            _ => {
                println!("⚠️ Unknown field: {}", name);
                continue;
            }
        }
    }

    println!("✅ Multipart parsing complete");

    // Validate that file was uploaded
    if file_data.is_empty() {
        eprintln!("❌ No file data found");
        return Err(HttpError::bad_request("No file was uploaded".to_string()));
    }

    // Validate form data
    println!("🔍 Validating form data...");
    form_data.validate()
        .map_err(|e| {
            eprintln!("❌ Validation error: {}", e);
            HttpError::bad_request(e.to_string())
        })?;

    println!("✅ Form validation passed");

    // Get recipient user
    println!("👤 Looking up recipient user...");
    let recipient_result = app_state.db_client
        .get_user(None, None, Some(&form_data.recipient_email))
        .await
        .map_err(|e| {
            eprintln!("❌ Database error: {}", e);
            HttpError::server_error(e.to_string())
        })?;

    let recipient_user = recipient_result.ok_or_else(|| {
        eprintln!("❌ Recipient not found: {}", form_data.recipient_email);
        HttpError::bad_request("Recipient user not found")
    })?;

    println!("✅ Recipient found: {}", recipient_user.email);

    // Get recipient's public key
    let public_key_str = match &recipient_user.public_key {
        Some(key) => key,
        None => {
            eprintln!("❌ Recipient has no public key");
            return Err(HttpError::bad_request("Recipient user has no public key"));
        }
    };

    println!("🔐 Decoding public key...");
    let public_key_bytes = STANDARD.decode(public_key_str)
        .map_err(|e| {
            eprintln!("❌ Base64 decode error: {}", e);
            HttpError::server_error(e.to_string())
        })?;

    let public_key = String::from_utf8(public_key_bytes)
        .map_err(|e| {
            println!("❌ UTF8 conversion error: {:?}", e);
            HttpError::server_error(e.to_string())
        })?;

    let public_key_pem = RsaPublicKey::from_pkcs1_pem(&public_key)
        .map_err(|e| {
            eprintln!("❌ PEM parse error: {}", e);
            HttpError::server_error(e.to_string())
        })?;

    println!("✅ Public key parsed");

    // Encrypt file
    println!("🔒 Encrypting file...");
    let (encrypted_aes_key, encrypted_data, iv) = encrypt_file(file_data, &public_key_pem).await?;
    println!("✅ File encrypted");

    let user_id = uuid::Uuid::parse_str(&user.user.id.to_string()).unwrap();

    println!("🔑 Hashing password...");
    let hash_password = password::hash(&form_data.password)
        .map_err(|e| {
            println!("❌ Password hash error: {:?}", e);
            HttpError::server_error(e.to_string())
        })?;

    let expiration_date = DateTime::parse_from_rfc3339(&form_data.expiration_date)
        .map_err(|e| {
            eprintln!("❌ Date parse error: {}", e);
            HttpError::server_error(e.to_string())
        })?
        .with_timezone(&Utc);

    let recipient_user_id = uuid::Uuid::parse_str(&recipient_user.id.to_string()).unwrap();

    println!("💾 Saving to database...");
    app_state.db_client
        .share_encrypted_file(
            user_id,
            file_name.clone(), 
            file_size, 
            recipient_user_id, 
            hash_password, 
            expiration_date, 
            encrypted_aes_key, 
            encrypted_data, 
            iv
        )
        .await
        .map_err(|e| {
            eprintln!("❌ Database save error: {}", e);
            HttpError::server_error(e.to_string())
        })?;

    println!("✅ Upload complete!");

    let response = ResponseDto {
        status: "success".to_string(),
        message: "File uploaded and encrypted successfully".to_string(),
    };

    Ok(Json(response))
}


pub async fn retrieve_file(
    Extension(app_state): Extension<Arc<AppState>>,
    Extension(user): Extension<JWTAuthMiddeware>,
    Json(body): Json<RetrieveFileDto>
) -> Result<impl IntoResponse, HttpError> {
    body.validate()
        .map_err(|e| HttpError::bad_request(e.to_string()))?;

    let user_id = uuid::Uuid::parse_str(&user.user.id.to_string()).unwrap();
    let shared_id = uuid::Uuid::parse_str(&body.shared_id.to_string()).unwrap();

    let shared_result = app_state.db_client
        .get_shared(shared_id.clone(), user_id.clone())
        .await
        .map_err(|e| HttpError::server_error(e.to_string()))?;

    let shared_data = shared_result.ok_or_else(|| {
        HttpError::bad_request("The requested shared link either does not exist or has expired.".to_string())
    })?;

    let match_password = password::compare(&body.password, &shared_data.password)
    .map_err(|e| HttpError::server_error(e.to_string()))?;

    if !match_password {
        return Err(HttpError::bad_request("The provided password is incorrect.".to_string()));
    }

    let file_id = match shared_data.file_id {
        Some(id) => id,
        None => {
            return Err(HttpError::bad_request("File ID is missing".to_string()));
        }
    };

    let file_result = app_state.db_client
        .get_file(file_id.clone())
        .await
        .map_err(|e| HttpError::server_error(e.to_string()))?;

    let file_data = file_result.ok_or_else(|| {
        HttpError::bad_request("The requested file either does not exist or has expired.".to_string())
    })?;

    let mut path = PathBuf::from("assets/private_keys");
    path.push(format!("{}.pem", user_id.clone()));

    let private_key = fs::read_to_string(&path)
        .map_err(|e| HttpError::server_error(e.to_string()))?;

    let private_key_pem = RsaPrivateKey::from_pkcs1_pem(&private_key)
        .map_err(|e| HttpError::server_error(e.to_string()))?;

    let decrypted_file = decrypt_file(
        file_data.encrypted_aes_key, 
        file_data.encrypted_file, 
        file_data.iv, 
        &private_key_pem
    ).await?;

    let response = Response::builder()
        .status(StatusCode::OK)
        .header("Content-Disposition", format!("attachment; filename=\"{}\"", file_data.file_name))
        .header("Content-Type", "application/octet-stream")
        .body(Body::from(decrypted_file))
        .map_err(|e| HttpError::server_error(e.to_string()))?;

    Ok(response)
}