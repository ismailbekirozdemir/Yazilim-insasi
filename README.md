# Erin Çakmakçı | İsmail Bekir Özdemir | Mehmet Şerif Şanlı
> Grup 3

# Yazılım İnşası — Otel Yönetim Sistemi (Rust & Web)

![Rust](https://img.shields.io/badge/Rust-2024_Edition-000000?style=for-the-badge&logo=rust&logoColor=white)
![Axum](https://img.shields.io/badge/Axum-0.8.9-1E293B?style=for-the-badge)
![SQLx](https://img.shields.io/badge/SQLx-0.8_MySQL-00758F?style=for-the-badge&logo=mysql&logoColor=white)
![Tokio](https://img.shields.io/badge/Tokio-Async-0F172A?style=for-the-badge)
![License](https://img.shields.io/badge/License-MIT-green?style=for-the-badge)

> **Yazılım İnşası** dersi kapsamında geliştirilen **modüler Otel Yönetim Sistemi**. Güçlü tipli (strongly typed) alan modelleri, `SQLx` ve `Tokio` tabanlı asenkron MySQL veri katmanı, `Axum` REST API sunucusu ve statik HTML/CSS/JavaScript yönetim arayüzünden oluşur.

---

## Genel Bakış

Bu proje, Otel Otomasyonu sisteminin üçüncü nesil mimarisidir; masaüstü prototiplerinden asenkron, tip güvenli bir Rust arka ucu ve web tabanlı ön yüz yapısına geçişi temsil eder:

- **v1 (Python / PyQt6 / SQLite):** [Otel-projesi](https://github.com/ismailbekirozdemir/Otel-projesi)
- **v2 (Java 17 / JavaFX 21 / SQLite):** [Otej-java](https://github.com/ismailbekirozdemir/Otej-java)
- **v3 (Rust / Axum / SQLx / MySQL + Web Arayüzü):** **Yazilim-insasi** *(bu depo)*

---

## Mimari ve Proje Yapısı

```text
Yazilim-insasi/
├── .env.example                 # Örnek ortam değişkenleri (DATABASE_URL, SERVER_ADDR)
├── baslat.bat                   # Sunucuyu başlatıp tarayıcıyı açan Windows betiği
├── admin_olustur.bat            # Yönetici hesabı oluşturma yardımcı betiği
├── Docs/                        # Analiz, tasarım, final raporları ve sunum
│   ├── 1.  Analiz_Raporu.pdf
│   ├── 2. Tasarim_Raporu.pdf
│   ├── 3. Final_Raporu.pdf
│   └── Sunum.html
├── backend/                     # Rust / Axum REST API sunucusu
│   ├── Cargo.toml
│   ├── scripts/
│   │   └── create_admin.php
│   └── src/
│       ├── main.rs              # Uygulama giriş noktası, sunucu ve zamanlayıcı kurulumu
│       ├── state.rs             # Paylaşılan uygulama durumu (AppState)
│       ├── error.rs             # Merkezi hata yönetimi ve MySQL hata eşlemesi
│       ├── middleware/          # Kimlik doğrulama ara katmanı (auth.rs)
│       ├── models/              # Alan varlıkları, DTO'lar ve durum kuralları
│       │   ├── admin.rs
│       │   ├── durum.rs         # Oda, rezervasyon ve ödeme durumu türleri
│       │   ├── fatura.rs
│       │   ├── musteri.rs       # Müşteri doğrulama ve T.C. kimlik maskeleme
│       │   ├── oda.rs
│       │   ├── rapor.rs
│       │   └── rezervasyon.rs
│       ├── db/                  # Asenkron SQLx MySQL havuzu ve repository katmanı
│       │   ├── mod.rs           # Bağlantı havuzu ve otomatik şema oluşturma
│       │   ├── admin_repo.rs
│       │   ├── musteri_repo.rs
│       │   ├── oda_repo.rs
│       │   ├── rapor_repo.rs
│       │   └── rez_repo.rs
│       ├── handlers/            # HTTP istek işleyicileri (auth, musteri, oda, odeme, rapor, rezervasyon)
│       └── routes/              # Axum yönlendirici tanımları
└── frontend/                    # Web yönetim arayüzü (HTML / CSS / JS)
    ├── index.html               # Ana yönetim paneli
    ├── oda-tut.html             # Hızlı oda tutma / rezervasyon sayfası
    ├── css/                     # Bileşen, düzen, giriş ve modal stilleri
    └── js/                      # API istemcisi, kimlik doğrulama ve sayfa modülleri
```

### Veritabanı Şeması (`backend/src/db/mod.rs`)

Uygulama başlangıcında MySQL üzerinde gerekli tablolar otomatik olarak oluşturulur:

- `odalar` — Oda envanteri, kapasite, ücret ve müsaitlik durumları
- `musteri` — Benzersiz T.C. kimlik numarası (`tc_kimlik`), telefon, e-posta ve doğum tarihi bilgilerini içeren müşteri kayıtları
- `rezervasyon` — Rezervasyon yaşam döngüsü, giriş/çıkış tarihleri, toplam tutar ve ödeme durumu
- `rezervasyon_misafir` — Bir rezervasyona bağlı ek misafirler için çoka-çok ilişki tablosu
- `fatura` — Rezervasyonlarla bire-bir ilişkili fatura ve ödeme kayıtları
- `adminler` — Yönetim paneli giriş bilgileri

---

## Teknoloji Yığını

| Paket / Teknoloji | Kullanım Amacı |
| :--- | :--- |
| `axum` (`0.8.9`) | HTTP yönlendirici ve REST API çatısı |
| `sqlx` (`0.8`) | Asenkron MySQL bağlantı havuzu ve sorgular |
| `tokio` (`1.54.2`) | Asenkron çalışma zamanı ve arka plan zamanlayıcıları |
| `tower-http` (`0.6`) | Statik ön yüz dosyalarının sunulması (`fs`) |
| `bcrypt` (`0.17`) | Yönetici parolalarının güvenli özetlenmesi |
| `serde` / `serde_json` | API modelleri için serileştirme ve deserileştirme |
| `rust_decimal` (`1.43.0`) | Ücret ve fatura hesaplamalarında hassas ondalık aritmetik |
| `chrono` (`0.4.46`) | Rezervasyon tarih ve zaman işlemleri |
| `uuid` (`1`) | Oturum / belirteç üretimi |
| `dotenvy` (`0.15.7`) | `.env` dosyasından yapılandırma yükleme |

---

## Kurulum ve Çalıştırma

### Gereksinimler
- **Rust araç zinciri** (`2024` edition / `rustc` 1.85+)
- Yerel veya uzak **MySQL** sunucusu

### Yapılandırma

`.env.example` dosyasını `.env` olarak kopyalayıp kendi veritabanı ve sunucu ayarlarınıza göre düzenleyin:

```env
DATABASE_URL=mysql://root:@127.0.0.1:3306/otel
SERVER_ADDR=127.0.0.1:3000
```

### Derleme ve Başlatma

```powershell
# Backend dizinine geçin
cd backend

# Tip kontrolü ve derleme
cargo check
cargo build

# Sunucuyu çalıştırın
cargo run
```

Windows ortamında doğrudan kök dizindeki `baslat.bat` dosyası ile sunucuyu başlatabilir ve tarayıcıda arayüzü açabilirsiniz. Yönetici hesabı oluşturmak için `admin_olustur.bat` dosyasını kullanabilirsiniz.

---

## Lisans

Bu proje **MIT Lisansı** ile lisanslanmıştır — ayrıntılar için [LICENSE](LICENSE) dosyasına göz atabilirsiniz.
