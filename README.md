# Yazılım İnşası — Hotel Management Backend (Rust)

![Rust](https://img.shields.io/badge/Rust-2024_Edition-000000?style=for-the-badge&logo=rust&logoColor=white)
![Axum](https://img.shields.io/badge/Axum-0.8-1E293B?style=for-the-badge)
![SQLx](https://img.shields.io/badge/SQLx-MySQL-00758F?style=for-the-badge&logo=mysql&logoColor=white)
![Tokio](https://img.shields.io/badge/Tokio-Async-0F172A?style=for-the-badge)
![Status](https://img.shields.io/badge/Status-In_Development-F59E0B?style=for-the-badge)
![License](https://img.shields.io/badge/License-MIT-green?style=for-the-badge)

> **Modular Hotel Management System backend written in Rust** for the Software Construction (*Yazılım İnşası*) course. Built with strongly typed domain models and an async MySQL repository layer powered by `SQLx` and `Tokio`, designed to expose REST endpoints via `Axum`.

---

## Overview

This project represents the third evolution of my Hotel Automation system — transitioning from desktop prototypes into an asynchronous, type-safe Rust backend:

- **v1 (Python / PyQt6 / SQLite):** [Otel-projesi](https://github.com/ismailbekirozdemir/Otel-projesi)
- **v2 (Java 17 / JavaFX 21 / SQLite):** [Otej-java](https://github.com/ismailbekirozdemir/Otej-java)
- **v3 (Rust / Axum / SQLx / MySQL):** **Yazilim-insasi** *(this repository — actively under development)*

---

## Architecture & Project Structure

```text
src/
├── main.rs                  # Application entry point (Axum HTTP wiring in progress)
├── models/                  # Domain entities & DTOs
│   ├── mod.rs
│   ├── oda.rs               # Room models (Odalar, OdaBilgisi)
│   ├── musteri.rs           # Guest model (Musteri)
│   ├── rezervasyon.rs       # Reservation & balance models (Rezervasyon, BorcBilgisi)
│   └── fatura.rs            # Billing & invoice model (Fatura)
└── db/                      # Async SQLx MySQL connection & repository layer
    ├── mod.rs               # MySQL pool initialization & automatic schema migration
    ├── oda_repo.rs          # Room queries & status operations
    ├── musteri_repo.rs      # Guest CRUD & lookup queries
    ├── rez_repo.rs          # Reservation & multi-guest transaction logic
    └── rapor_repo.rs        # Reporting & revenue queries
```

### Database Schema (`src/db/mod.rs`)

On startup, `Db::veritabani_olustur()` ensures the InnoDB `utf8mb4` schema exists in MySQL:
- `odalar` — Room inventory, capacity, and availability status
- `musteri` — Guest profiles with unique national ID (`tc_kimlik`), phone, and email constraints
- `rezervasyon` — Booking lifecycle, check-in/check-out dates, total fee, and payment state
- `rezervasyon_misafir` — Many-to-many association for additional guests per reservation
- `fatura` — One-to-one billing records linked to reservations

---

## Tech Stack

| Crate | Purpose |
| :--- | :--- |
| `axum` (`0.8.9`) | HTTP router and REST API framework |
| `sqlx` (`0.9.1`) | Async MySQL connection pool (`MySqlPool`) and queries |
| `tokio` (`1.54.2`) | Asynchronous runtime |
| `serde` (`1.0.230`) | Serialization / deserialization for API models |
| `rust_decimal` (`1.43.0`) | Exact decimal arithmetic for pricing and invoices |
| `chrono` (`0.4.46`) | Date & timestamp handling for bookings |
| `dotenvy` (`0.15.7`) | `.env` configuration loader (`DATABASE_URL`) |

---

## Getting Started

### Prerequisites
- **Rust toolchain** (2024 edition / `rustc` 1.85+)
- **MySQL** server running locally or remotely

### Configuration & Build

Set `DATABASE_URL` in your environment or `.env` file (defaults to `mysql://root:sifre@localhost:3306/otel`):

```powershell
# Example .env
DATABASE_URL=mysql://root:password@localhost:3306/otel
```

```powershell
# Type-check & compile
cargo check
cargo build

# Run
cargo run
```

---

## License

This project is licensed under the MIT License — see the [LICENSE](LICENSE) file for details.
