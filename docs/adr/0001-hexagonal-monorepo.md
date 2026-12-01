# ADR 0001 — Hexagonal Clean Architecture, Cargo + pnpm Monorepo ve Zero-Panic Rust Politikası

- **Durum:** Kabul Edildi
- **Tarih:** 2026-12-01
- **Kapsam:** Tüm MyLand monorepo'su (`crates/`, `apps/`, `packages/`, root `Cargo.toml`, `package.json`)

---

## Bağlam

MyLand; Rust tabanlı bir VPS sunucusu (`apps/server`), saf Rust bir yerel önbellek motoru (`crates/myland-local`), paylaşılan bir domain çekirdeği (`crates/myland-core`), paylaşılan bir Svelte 5 tasarım sistemi (`packages/ui`) ve Tauri v2 masaüstü istemcisinden (`apps/desktop`) oluşur.

İlerleyen fazlarda (v2 Web SvelteKit, v3 Mobil ve yeni kişisel hizmetler) kod tabanının büyümesi beklenmektedir. Çoklu repo yaklaşımı domain modellerinde sürüm kaymasına (schema drift) yol açarken, katmansız bir sunucu tasarımı iş kurallarını `axum` veya `sqlx` ayrıntılarına kilitleyerek test edilebilirliği ve bakım hızını düşürür.

Ayrıca kişisel finans, belge arşivi ve kimlik doğrulama yöneten bir sistemde çalışma zamanı panikleri (`unwrap`/`expect`/`panic!`) veya kontrolsüz bellek kullanımı (`unsafe`) kabul edilemez.

---

## Karar

### 1. Hibrit Cargo + pnpm Monorepo

Tek bir git deposunda iki ekosistem kendi yerel araçlarıyla yönetilir:

- **Cargo Workspace (`Cargo.toml`):**
  - Üyeler: `crates/myland-core`, `crates/myland-local`, `apps/server`.
  - Hariç tutulan: `apps/desktop/src-tauri` (`exclude` listesinde). Tauri kabuğu, Linux'ta `webkit2gtk-4.1` ve `gtk-3` sistem kütüphanelerine bağımlıdır; bu kabuğu root workspace dışında tutmak, sunucu ve CI ortamlarında tüm saf Rust mantığının (`myland-core`, `myland-local`, `myland-server`) ek GUI bağımlılığı olmadan derlenip test edilmesini sağlar.
- **pnpm Workspace (`pnpm-workspace.yaml`):**
  - Üyeler: `packages/*` (`@myland/ui`) ve `apps/*` (`@myland/desktop`, gelecekte `@myland/web`).
  - Root `package.json` tek bir kalite kapısı sunar: `pnpm verify`.

### 2. Katı Hexagonal Clean Architecture (Ports & Adapters)

`apps/server` dört sıkı ayrılmış katmana bölünür ve bağımlılık okları yalnızca dıştan içe (`interfaces`/`infrastructure` -> `application` -> `domain`) yönlenir:

- **`domain/`:** Saf iş kuralları, `thiserror` tabanlı `DomainError`, `User` varlığı ve repository/servis port trait'leri (`UserRepository`, `RefreshTokenRepository`, `TaskRepository`, `HabitRepository`, `NoteRepository`, `FinanceRepository`, `DocumentRepository`, `BlobStore`, `PasswordHasher`, `TokenProvider`). Bu katmanda **kesinlikle `axum`, `sqlx` veya `reqwest` import'u bulunmaz.**
- **`application/`:** Use-case servisleri (`AuthService`, `TaskService`, `NoteService`, `FinanceService`, `DocumentService`, `SyncService`, `DashboardService`). Yalnızca `Arc<dyn Port>` üzerinden domain sözleşmeleriyle konuşur.
- **`infrastructure/`:** Somut adaptörler:
  - `postgres/`: `sqlx` PostgreSQL 16 repository'leri ve SQL migration dosyaları.
  - `memory/`: Canlı PostgreSQL gerektirmeden milisaniyeler içinde hermetik birim ve HTTP entegrasyon testleri çalıştıran thread-safe bellek içi adaptörler.
  - `security/`: Argon2id parola özetleyici ve HS256 JWT + SHA-256 rotating refresh token sağlayıcısı.
  - `storage/`: Path-traversal korumalı, boyut sınırlı (`25 MB`) ve canonical path doğrulamalı `LocalBlobStore`.
- **`interfaces/http/`:** Axum 0.8 yönlendiricisi, kimlik doğrulama extractor'ı, RFC 7807 `ProblemDetails` dönüşümü, `Idempotency-Key` ara katmanı ve `utoipa` OpenAPI çıktısı.

Aynı Ports & Adapters ilkesi `crates/myland-local` (`TokenStore`, `RemoteApi`) ve `apps/desktop` (`MyLandClient` -> `tauriAdapter` / `webFallbackAdapter`) katmanlarında da uygulanır.

### 3. Google Engineering Practices Uyumu

- **Küçük, Tek Sorumluluklu Modüller:** Her crate ve servis açık bir sınır taşır; ortak tipler yalnızca `myland-core` içinde yaşar.
- **Hermetik ve Deterministik Testler:** Sunucu HTTP entegrasyon testleri `tower::ServiceExt::oneshot` + `infrastructure/memory` ile, yerel motor testleri geçici SQLite dosyaları (`tempfile`) + `wiremock` ile dış ağa veya veritabanı daemon'una bağımlı olmadan çalışır.
- **Tutarlı Stil ve Otomatik Kapılar:** `rustfmt.toml` (`edition = "2024"`, `max_width = 100`) ve `pnpm verify` tüm geliştirme ve inceleme süreçlerinde tek standarttır.
- **Hassas Değer Nesneleri:** Kimlikler sıralanabilir UUIDv7 (`EntityId(Uuid)`), parasal tutarlar ise kayan nokta (`f64`) hatalarından kaçınmak için tamsayı alt birim (`Money { minor_units: i64, currency: Currency }`) + taşma/para birimi kontrollü `checked_add`/`checked_sub` metotlarıyla modellenir.

### 4. Zero-Panic ve Güvenli Rust Lint Politikası

Root `Cargo.toml` üzerinden tüm workspace crate'lerine merkezi lint politikası uygulanır:

```toml
[workspace.lints.rust]
unsafe_code = "forbid"
missing_debug_implementations = "warn"

[workspace.lints.clippy]
unwrap_used = "deny"
expect_used = "deny"
panic = "deny"
todo = "deny"
unimplemented = "deny"
dbg_macro = "deny"
pedantic = { level = "warn", priority = -1 }
```

Üretim kodunda her hata `Result<T, E>` ile açıkça modellenir ve üst katmana RFC 7807 `ProblemDetails` veya `LocalError` olarak taşınır.

---

## Değerlendirilen Alternatifler

1. **Ayrı Git Depoları (Server / Desktop / UI):** Domain DTO değişikliklerinde senkronizasyon maliyeti ve sürüm uyuşmazlığı riski yüksek olduğu için reddedildi.
2. **Katmansız CRUD Sunucusu (Handler içinde doğrudan SQLx):** İlk gün daha az dosya üretir, ancak hermetik bellek içi testleri zorlaştırır ve gelecekteki storage/auth değişimlerinde iş kurallarına sızıntı yapar. Reddedildi.
3. **`src-tauri` Paketini Root Cargo Workspace'e Dahil Etmek:** Linux WebKit/GTK sistem paketleri olmayan sunucu veya CI ortamlarında `cargo test --workspace` çalışmasını engellediği için reddedildi.

---

## Sonuçlar ve Ödünleşimler

- **Artıları:**
  - `myland-core` değişiklikleri sunucu ve masaüstü istemcisinde derleme anında (compile-time) tip güvenliğiyle doğrulanır.
  - PostgreSQL kurulu olmadan dahi tüm API ve iş mantığı entegrasyon testleri saniyeler içinde koşar.
  - Zero-panic lint'leri beklenmeyen sunucu/istemci çökmelerini derleme aşamasında yakalar.
- **Ödünleşimleri:**
  - Trait portları ve bellek içi adaptörler nedeniyle başlangıçta daha fazla dosya ve boilerplate yazılır.
  - `apps/desktop/src-tauri` için native Tauri derlemeleri ayrıca `pnpm dev:tauri` veya `src-tauri` dizininde çalıştırılır.

---

## Doğrulama Kriterleri

- `cargo fmt --all -- --check` hatasız geçer.
- `cargo clippy --workspace --all-targets -- -D warnings` sıfır uyarıyla geçer.
- `apps/server/src/domain/` altında `axum` veya `sqlx` bağımlılığı bulunmaz.
- Üretim Rust dosyalarında `.unwrap()`, `.expect()`, `panic!`, `todo!`, `unsafe` kullanılmaz.
