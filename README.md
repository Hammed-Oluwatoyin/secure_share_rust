# Rust Backend File Share with End-to-End Encryption

A production-ready **Rust backend API** for secure file sharing with **end-to-end encryption (E2EE)**. Built with **Axum**, **PostgreSQL**, and **SQLx**, this service ensures privacy, performance, and strong security guarantees.

---

## 📌 Features

* 🔐 End-to-End Encrypted file sharing
* 🔑 JWT-based authentication & authorization
* 🧂 Secure password hashing with Argon2
* 📁 Upload, send, and receive encrypted files
* 👥 User search & file lists
* ⏱ Background jobs with cron scheduling
* 🪵 Structured logging & tracing
* ⚡ Async, high-performance Rust backend

---

## 🧰 Tech Stack

* **Rust** – Systems programming language
* **Axum** – Async web framework
* **Tokio** – Async runtime
* **PostgreSQL** – Relational database
* **SQLx** – Compile-time checked async SQL
* **Argon2** – Password hashing
* **jsonwebtoken (JWT)** – Authentication
* **AES / RSA / Base64 / Rand** – Cryptography
* **Serde / Serde JSON** – Serialization
* **Tower & Tower-HTTP** – Middleware, CORS, tracing
* **Tracing Subscriber** – Structured logging
* **UUID & Chrono** – Identifiers & timestamps

---

## 🚀 Getting Started

### ✅ Prerequisites

* **Rust 1.58+** (install via rustup)
* **PostgreSQL** running locally
* **pgAdmin4** or psql

---

## 📦 Installation & Setup

### 1️⃣ Clone the repository

```bash
git clone https://github.com/AarambhDevHub/file-share-rust-backend.git
cd file-share-rust-backend
```

---

### 2️⃣ Environment variables

Create an environment file from the template:

```bash
cp .env.example .env
```

Edit `.env`:

```env
# -----------------------------------------------------------------------------
# Database (PostgreSQL)
# -----------------------------------------------------------------------------
DATABASE_URL=postgresql://postgres:root@localhost:5432/file_share_db

# -----------------------------------------------------------------------------
# JSON Web Token
# -----------------------------------------------------------------------------
JWT_SECRET_KEY=super_secure_secret_key
JWT_MAXAGE=60
```

⚠️ **Do not commit `.env`**

---

### 3️⃣ Create the database (required)

SQLx **does not create databases automatically**.

Using **pgAdmin4**:

1. Open pgAdmin4
2. Right-click **Databases**
3. Create → Database
4. Name it `file_share_db`
5. Save

---

### 4️⃣ Install dependencies & build

```bash
cargo build
```

Cargo will automatically download and compile all dependencies.

---

### 5️⃣ Install SQLx CLI (one-time)

```bash
cargo install sqlx-cli --no-default-features --features postgres
```

---

### 6️⃣ Run database migrations

```bash
sqlx migrate run
```

This creates all required tables.

---

### 7️⃣ (Recommended) SQLx Offline Mode

SQLx validates SQL **at compile time**. To avoid build errors when the DB is unavailable:

```bash
cargo sqlx prepare
```

This generates `.sqlx/` metadata used during builds.

---

### 8️⃣ Start the server

```bash
cargo run
```

Server runs at:

```
http://localhost:3000
```

---

## 📡 API Endpoints

### 🔐 Authentication

* `POST /api/auth/register`
* `POST /api/auth/login`

### 👤 Users

* `GET /api/users/me`
* `PUT /api/users/name`
* `PUT /api/users/password`
* `GET /api/users/search-emails`

### 📁 Files

* `POST /api/file/upload`
* `GET /api/file/retrieve`

### 📤 File Lists

* `POST /api/list/send`
* `GET /api/list/receive`

All file and user endpoints require authentication.

---

## 🧨 Common Errors & Fixes

### ❌ SQLx `query_as!` macro error

Cause:

* Database does not exist
* Migrations not run
* Invalid `DATABASE_URL`

Fix:

```bash
sqlx migrate run
cargo sqlx prepare
cargo build
```

---

### ❌ Connection refused

* PostgreSQL not running
* Wrong port / credentials

Check:

```bash
psql -U postgres -h localhost
```

---

## 🧪 Development Tips

* Use `cargo watch -x run` for hot reload
* Enable `RUST_LOG=debug` for verbose logs
* Use Postman or curl for API testing

---

## 🐳 Docker (Optional – Recommended)

Docker support can be added for:

* PostgreSQL
* App service
* One-command startup

> Ask if you want a full Docker Compose setup.

---

## 📄 License

This project is licensed under the **MIT License**.

See `LICENSE` for details.

---

## ☕ Support

If this project helped you:

* ⭐ Star the repository
* 🤝 Contribute improvements
* 💬 Open issues for bugs or ideas
