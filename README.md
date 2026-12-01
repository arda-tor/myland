# MyLand — Kişisel e-Devlet Kontrol Merkezi

MyLand, günlük yaşamın kritik verilerini tek bir merkezde, kendi kontrolünüzdeki sunucuda (self-hosted VPS) güvenle yönetmek için geliştirilmiş **kişisel "e-Devlet" kontrol merkezidir**. Görevler, alışkanlıklar, notlar, kişisel finans, abonelikler ve belge arşivi gibi modülleri tek bir modüler kabuk altında toplar; masaüstünde yerel **SQLite WAL + FTS5** önbelleği sayesinde çevrimdışıyken dahi tüm verilere milisaniyeler içinde salt-okunur erişim ve evrensel arama (`Ctrl+K`) sunar.

---

## Proje Vizyonu

- **Tek Sahip, Tam Egemenlik:** Veriler üçüncü parti bulutlarda değil, kendi VPS'inizdeki PostgreSQL veritabanında ve dosya deposunda tutulur.
- **Kişisel e-Devlet Modülerliği:** Yeni kişisel hizmetler (sağlık, araç bakımı, envanter vb.) çekirdek kabuğu bozmadan **Module Registry** üzerinden Hizmetler Kataloğu, Ana Panel ve Evrensel Arama'ya tak-çalıştır biçimde eklenir.
- **Çevrimdışı Güvenilirlik, Sıfır Çakışma:** Masaüstü istemcisi çevrimdışıyken yerel SQLite + FTS5 kopyası üzerinden tam okuma ve arama sağlar; yazma işlemleri yalnızca VPS erişilebilirken (`Online`) gerçekleştirilir. Böylece CRDT çakışma karmaşıklığı oluşmaz ve gelecekteki Web/Mobil istemcilerle tam uyum korunur.
- **Yüksek Mühendislik ve Tasarım Disiplini:** Rust tarafında zero-panic lint politikası ve Hexagonal Clean Architecture; arayüz tarafında `design-taste-frontend` (tasteskill 2.5.1) anti-slop tasarım sistemi uygulanır.

---

## Teknoloji Yığını

| Katman | Teknoloji | Rol |
| --- | --- | --- |
| **Sunucu (VPS)** | Rust (Edition 2024), Axum 0.8, SQLx 0.8, PostgreSQL 16 | Tek doğruluk kaynağı (Single Source of Truth), Hexagonal Clean Architecture, `/api/v1/*` REST API + OpenAPI (`utoipa`) |
| **Güvenlik** | Argon2id, JWT (HS256, 15 dk), Rotating Refresh Token (SHA-256), Caddy TLS | Tek kullanıcılı güvenli oturum, `Idempotency-Key` koruması, otomatik HTTPS |
| **Yerel Motor** | Rust, `rusqlite` (bundled SQLite WAL + FTS5), `reqwest` | Çevrimdışı salt-okunur önbellek, milisaniyelik tam metin araması, yazma kilidi (`Online` / `OfflineReadOnly`) |
| **Masaüstü Kabuğu** | Tauri v2, Svelte 5 (Runes), TypeScript, Vite | Hafif yerel masaüstü istemcisi, `Ctrl+K` Command Palette, Modüler Hizmetler kabuğu |
| **Tasarım Sistemi** | `@myland/ui` (Svelte 5 + Saf CSS Token'ları) | Anti-slop sistem (%90–95 nötr yüzey, sıfır mor/lavanta, tek kobalt mavi vurgu, 44px hedefler, sessiz hareket) |
| **Dağıtım** | Multi-stage Docker, Docker Compose, Caddy | Tek komutla yerel geliştirme ve VPS üretim ortamı |

---

## Monorepo Yapısı

Proje, Rust için **Cargo workspace** ve TypeScript/Svelte için **pnpm workspace** hibrit monorepo düzeniyle yönetilir:

```text
myland/
├── Cargo.toml                  # Root Cargo workspace & zero-panic lint politikası
├── package.json                # Root pnpm script'leri (dev, lint, test, verify)
├── pnpm-workspace.yaml         # packages/* ve apps/* tanımları
├── rustfmt.toml                # Rust biçimlendirme kuralları (edition 2024, max_width 100)
├── crates/
│   ├── myland-core/            # Ortak domain modelleri, EntityId (UUIDv7), Money (minor units), DTO'lar, ProblemDetails
│   └── myland-local/           # Saf Rust yerel motor: SQLite WAL + FTS5 önbellek, TokenStore, HTTP istemci, OfflineReadOnly kilidi
├── apps/
│   ├── server/                 # Axum + PostgreSQL VPS sunucusu (domain / application / infrastructure / interfaces)
│   └── desktop/                # Svelte 5 + Vite arayüzü ve ince Tauri v2 kabuğu (src-tauri/)
├── packages/
│   └── ui/                     # @myland/ui — paylaşılan Svelte 5 bileşenleri ve design-taste CSS token'ları
├── deploy/                     # Dockerfile, docker-compose.yml, docker-compose.prod.yml, Caddyfile, .env.example
└── docs/
    ├── roadmap.md              # Faz 1 / Faz 2 / Faz 3 yol haritası ve Definition of Done listeleri
    └── adr/                    # Mimari Karar Kayıtları (ADR 0001, 0002, 0003)
```

> **Not:** `apps/desktop/src-tauri` root `Cargo.toml` içinde bilinçli olarak `exclude` edilmiştir. Böylece GTK/WebKit kütüphanelerinin kurulu olmadığı CI veya sunucu ortamlarında `cargo test --workspace` ve `cargo clippy --workspace` komutları sorunsuz çalışır.

---

## API Yüzeyi (v1)

Sunucu tüm uç noktaları `/api/v1` ön eki altında ve RFC 7807 `ProblemDetails` hata formatıyla sunar:

- **Sistem & Dokümantasyon:** `GET /api/v1/health`, `GET /api/v1/openapi.json`
- **Kimlik Doğrulama:** `POST /api/v1/auth/setup`, `POST /api/v1/auth/login`, `POST /api/v1/auth/refresh`, `POST /api/v1/auth/logout`, `GET /api/v1/auth/me`
- **Senkronizasyon & Özet:** `GET /api/v1/sync?since=<iso8601>`, `GET /api/v1/dashboard/summary`
- **Görevler & Alışkanlıklar:** `/api/v1/tasks`, `/api/v1/habits`, `/api/v1/habits/{id}/logs`
- **Notlar:** `/api/v1/notes`
- **Finans & Abonelikler:** `/api/v1/finance/transactions`, `/api/v1/finance/subscriptions`
- **Belge & Evrak Arşivi:** `/api/v1/documents`, `/api/v1/documents/{id}/file`

---

## Yerel Geliştirme Kurulumu

### 1. Temel Araçlar

- **Rust** (Edition 2024 destekli güncel stable toolchain, `rustfmt` ve `clippy` bileşenleriyle)
- **Node.js** `>= 22.0.0` ve **pnpm** `>= 10.0.0` (`pnpm@10.33.0`)
- **Docker** ve **Docker Compose** (yerel PostgreSQL 16 örneği için)

### 2. Linux (Debian / Ubuntu) Tauri v2 Sistem Ön Koşulları

Native Tauri v2 masaüstü penceresini (`pnpm dev:tauri`) derlemek için aşağıdaki sistem kütüphanelerinin kurulu olması gerekir:

```bash
sudo apt-get update
sudo apt-get install -y \
  build-essential \
  pkg-config \
  libwebkit2gtk-4.1-dev \
  libgtk-3-dev \
  librsvg2-dev \
  libayatana-appindicator3-dev \
  libssl-dev
```

> Tarayıcı önizlemesi (`pnpm dev:desktop`), sunucu (`pnpm dev:server`) ve `crates/myland-local` birim/entegrasyon testleri için bu GTK/WebKit paketleri gerekmez.

### 3. Bağımlılıkları Yükleme ve Ortam Değişkenleri

```bash
pnpm install
cp deploy/.env.example .env
```

`.env` dosyasında `DATABASE_URL`, `JWT_SECRET` ve isteğe bağlı `STORAGE_DIR` değerlerini yerel ortamınıza göre gözden geçirin.

### 4. Servisleri Çalıştırma

```bash
# 1. Yalnızca yerel PostgreSQL 16 veritabanını başlat (Docker Compose)
docker compose -f deploy/docker-compose.yml up -d postgres

# 2. Rust VPS Sunucusu (varsayılan HTTP API — 127.0.0.1:8080)
pnpm dev:server

# 3. Masaüstü Arayüzü — Tarayıcı geliştirme modu
pnpm dev:desktop

# 4. Masaüstü Uygulaması — Native Tauri v2 penceresi
pnpm dev:tauri
```

> **İpucu:** `docker compose -f deploy/docker-compose.yml up -d` (servis adı olmadan) hem `postgres` hem de konteyner içindeki `server` servisini `127.0.0.1:8080` portunda birlikte başlatır. Sunucuyu doğrudan `pnpm dev:server` ile çalıştıracaksanız port çakışmasını önlemek için yalnızca `postgres` servisini ayağa kaldırın.

---

## Doğrulama ve Kalite Kapısı Komutları

Değişiklikleri göndermeden önce aşağıdaki doğrulama komutlarının tamamı sıfır hata ve sıfır uyarı ile geçmelidir:

```bash
# Tüm kalite kapısını tek komutta çalıştır (Rust lint + Rust test + TS/Svelte check + TS test + Web build)
pnpm verify
```

Adım adım doğrulama komutları:

```bash
# Rust biçimlendirme ve zero-panic Clippy denetimi
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings

# Tüm Rust workspace testleri (myland-core, myland-server entegrasyon, myland-local SQLite/FTS5/wiremock)
cargo test --workspace

# Tasarım sistemi (@myland/ui) tip kontrolü ve tasarım kuralları testleri
pnpm --filter @myland/ui check
pnpm --filter @myland/ui test

# Masaüstü arayüzü (@myland/desktop) tip kontrolü ve birim testleri
pnpm --filter @myland/desktop check
pnpm --filter @myland/desktop test

# Frontend üretim derlemesi
pnpm build:web
```

---

## Mimari Dokümantasyon

- [Yol Haritası ve Faz Planı](docs/roadmap.md)
- [ADR 0001 — Hexagonal Clean Architecture ve Cargo + pnpm Monorepo](docs/adr/0001-hexagonal-monorepo.md)
- [ADR 0002 — SQLite WAL + FTS5 Çevrimdışı Salt-Okunur Önbellek ve Online-Only Yazma](docs/adr/0002-offline-read-only-cache.md)
- [ADR 0003 — Design-Taste (tasteskill 2.5.1) Anti-Slop Tasarım Sistemi](docs/adr/0003-design-taste-system.md)
