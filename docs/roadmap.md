# MyLand — Ürün Yol Haritası

Bu belge MyLand'in ("Kişisel e-Devlet") fazlara ayrılmış geliştirme planını ve her faz için **Tamamlanma Kriterlerini (Definition of Done — DoD)** tanımlar.

---

## Faz 1 (v1) — Çekirdek Kabuk ve 4 Temel Kişisel Hizmet

**Hedef:** Kendi VPS'inizde çalışan güvenilir bir sunucu, çevrimdışı salt-okunur erişim ve evrensel arama sunan bir masaüstü istemcisi ve günlük hayatın 4 temel alanını yöneten modüllerle uçtan uca çalışan ilk sürüm.

### Kapsam

1. **Çekirdek Sunucu (`apps/server` + `crates/myland-core`)**
   - Hexagonal Clean Architecture (`domain`, `application`, `infrastructure`, `interfaces/http`).
   - Tek kullanıcılı güvenli kurulum (`POST /api/v1/auth/setup`), Argon2id parola özetleme, 15 dakikalık JWT erişim token'ı ve SHA-256 özetli dönen (rotating) refresh token mekanizması.
   - `Idempotency-Key` destekli yazma uç noktaları, RFC 7807 `ProblemDetails` hata yanıtları, `utoipa` OpenAPI şeması (`/api/v1/openapi.json`).
   - Artımlı delta senkronizasyon (`GET /api/v1/sync?since=...`) ve özet uç noktası (`GET /api/v1/dashboard/summary`).
   - Path-traversal korumalı yerel dosya deposu (`LocalBlobStore`, 25 MB yükleme sınırı, SHA-256 doğrulama).
2. **Yerel Masaüstü Motoru (`crates/myland-local`)**
   - SQLite WAL + FTS5 (`search_index`) yerel önbelleği.
   - `ConnectivityState` (`Online` / `OfflineReadOnly`) durum makinesi: çevrimdışı modda tüm okumalar ve FTS5 arama çalışır, tüm yazmalar `LocalError::OfflineReadOnly` ile engellenir.
   - `TokenStore` (`FileTokenStore` `0600` izinleriyle; OS keyring adaptörüne hazır port arayüzü).
3. **Tasarım Sistemi ve Masaüstü Kabuğu (`packages/ui` + `apps/desktop`)**
   - `@myland/ui` Svelte 5 bileşenleri (`Button`, `Card`, `Input`, `Textarea`, `Select`, `Badge`, `StatusBadge`, `PageHeader`, `EmptyState`, `Modal`, `CommandPalette`).
   - `Module Registry`: Yeni hizmetlerin Ana Panel, Hizmetler Kataloğu ve `Ctrl+K` Evrensel Arama'ya otomatik kayıt edilmesi.
   - Dark (varsayılan) ve Light tema geçişi, `StatusBadge` ile anlık Online / Çevrimdışı Salt-Okunur göstergesi.
4. **v1 Kişisel Hizmet Modülleri**
   - **Görevler & Alışkanlıklar:** Durum/öncelik/son tarih filtreli görevler, haftalık alışkanlık takip çizelgesi (`tasks`, `habits`, `habit_logs`).
   - **Notlar & Bilgi Kasası:** Bölünmüş liste + Markdown düzenleyici/önizleme, etiket filtreleme, sabitleme (`notes`).
   - **Finans & Abonelikler:** TRY/USD/EUR kuruş hassasiyetli (`minor_units: i64`) gelir/gider kayıtları, aylık bakiye özeti, yenileme tarihli abonelikler (`transactions`, `subscriptions`).
   - **Belge & Evrak Arşivi:** Kategorize edilmiş evrak kayıtları, dosya yükleme/indirme, son geçerlilik ve garanti geri sayımı (`documents`).
5. **VPS Dağıtımı (`deploy/`)**
   - Multi-stage `Dockerfile`, yerel `docker-compose.yml`, üretim `docker-compose.prod.yml`, otomatik TLS için `Caddyfile` ve `.env.example`.

### Faz 1 Definition of Done (DoD)

- [ ] `cargo fmt --all -- --check` sıfır farkla geçer.
- [ ] `cargo clippy --workspace --all-targets -- -D warnings` sıfır uyarıyla geçer; üretim Rust kodunda `.unwrap()`, `.expect()`, `panic!`, `todo!`, `unsafe` bulunmaz.
- [ ] `cargo test --workspace` tüm `myland-core`, `myland-server` (auth, CRUD, soft-delete, sync, upload/path-traversal) ve `myland-local` (SQLite, FTS5, offline read-only kilidi, `wiremock`) testlerini geçirir.
- [ ] `pnpm --filter @myland/ui check && pnpm --filter @myland/ui test` ve `pnpm --filter @myland/desktop check && pnpm --filter @myland/desktop test` ile `pnpm build:web` hatasız tamamlanır.
- [ ] Çevrimdışı sözleşme hem `myland-local` hem de `apps/desktop` arayüzünde doğrulanır: çevrimdışı modda okumalar ve `Ctrl+K` araması çalışır, yazma işlemleri tamamen engellenir.
- [ ] `design-taste-frontend` (tasteskill 2.5.1) denetimi geçer: sıfır mor/lavanta, saf `#000` yok, glassmorphism/tilt/scroll-reveal yok, min 13px/16px tipografi, min 44px tıklama hedefi, görünür `<label>`, `prefers-reduced-motion` desteği.
- [ ] `deploy/` dosyaları (Dockerfile, Compose, Caddyfile, `.env.example`) sunucu ortam değişkenleri ve uç noktalarıyla tutarlıdır.

---

## Faz 2 (v2) — Web İstemcisi (SvelteKit) ve Çift Yönlü Çoklu Cihaz

**Hedef:** Masaüstü uygulaması kurulu olmayan bilgisayarlardan da kendi alan adınız üzerinden tam okuma ve yazma (two-way) erişimi sunan SvelteKit web istemcisi ve gelişmiş hesap/yedekleme güvenliği.

### Kapsam

1. **SvelteKit Web İstemcisi (`apps/web`)**
   - `@myland/ui` bileşenlerini ve OpenAPI sözleşmesini doğrudan paylaşan tam çift yönlü (two-way) web uygulaması.
   - Masaüstü kabuğu ile aynı `Module Registry` ve `Ctrl+K` evrensel arama deneyimi.
   - Güvenli `HttpOnly` / `SameSite=Strict` çerez veya BFF oturum köprüsü.
2. **Canlı Senkronizasyon ve Oturum Yönetimi**
   - Sunucudan istemcilere hafif delta bildirimi (SSE — Server-Sent Events) ile açık masaüstü/web sekmelerinin anında güncellenmesi.
   - Aktif cihaz/oturum listesi ve tek tıkla oturum iptali (`refresh_tokens` yönetimi).
   - İsteğe bağlı WebAuthn / Passkey veya TOTP 2FA desteği.
3. **Veri Taşınabilirliği ve Yedekleme**
   - Tek tıkla tam kişisel veri dışa aktarımı (JSON + Markdown + CSV + belge arşivi ZIP).
   - Otomatik şifreli PostgreSQL + blob yedekleme betikleri (S3/R2/B2 veya uzak SSH hedefine `age`/restic ile).
   - OS Keyring (`keyring` crate) adaptörünün `myland-local` `TokenStore` portuna bağlanması.

### Faz 2 Definition of Done (DoD)

- [ ] `apps/web` tüm v1 modüllerinde çevrimiçi okuma ve yazma işlemlerini VPS API'si üzerinden hatasız çalıştırır.
- [ ] `@myland/ui` bileşenleri `apps/desktop` ve `apps/web` arasında kod tekrarı olmadan paylaşılır; her iki istemci de `design-taste-frontend` denetiminden geçer.
- [ ] Web ve Desktop aynı anda açıkken bir tarafta yapılan yazma işlemi delta sync ile diğer tarafta tutarlı biçimde görünür; veri çakışması yaşanmaz.
- [ ] Aktif oturum iptali ve 2FA/Passkey akışları entegrasyon testleriyle doğrulanır.
- [ ] Tam dışa aktarım paketi eksiksiz üretilir ve sıfır veritabanına geri yükleme (restore) tatbikatı başarıyla doğrulanır.

---

## Faz 3 (v3) — Mobil İstemci ve Genişleyen Kişisel Hizmetler

**Hedef:** Hareket halindeyken belgelere, notlara ve finans özetine ulaşabilen mobil istemci ve kişisel e-Devlet kataloğunu zenginleştiren yeni modüller.

### Kapsam

1. **Mobil İstemci (`apps/mobile` — Tauri v2 Mobile veya PWA)**
   - `crates/myland-local` önbellek motorunun (Tauri Mobile) veya salt-okunur çevrimdışı PWA önbelleğinin mobil ekranlara uyarlanması.
   - Çevrimdışıyken kimlik/evrak/not görüntüleme, çevrimiçiyken hızlı görev, harcama ve fotoğraf/belge ekleme.
   - Biyometrik kilit açma ve güvenli yerel token saklama.
2. **Yeni Kişisel e-Devlet Hizmet Modülleri**
   - **Sağlık & Randevu Defteri:** Tahlil PDF'leri, ilaç/aşı kayıtları ve kontrol hatırlatıcıları.
   - **Araç & Mülk Takibi:** Bakım geçmişi, muayene/sigorta/kasko bitiş tarihleri, yakıt ve gider analizi.
   - **Envanter & Garanti Kasası:** Elektronik/ev eşyası seri numaraları, fatura bağlantıları ve garanti süreleri.
   - **Kişisel Rehber & Önemli Günler:** Aile/yakın bilgileri, doğum günü ve yıllık hatırlatmalar.
   - **Bildirim & Hatırlatma Motoru:** Yaklaşan abonelik, belge süresi ve görev bildirimleri (yerel masaüstü bildirimi, e-posta veya kişisel Telegram botu).

### Faz 3 Definition of Done (DoD)

- [ ] Mobil istemcide çevrimdışı salt-okunur okuma ve çevrimiçi yazma sözleşmesi (ADR 0002) otomatik testlerle doğrulanır.
- [ ] Eklenen her yeni hizmet modülü, çekirdek kabukta kırıcı değişiklik gerektirmeden `Module Registry`, `GET /api/v1/sync` ve FTS5 evrensel arama sözleşmesine tam uyar.
- [ ] Bildirim/hatırlatma motoru idempotent çalışır; tekrarlayan sahte bildirim üretmez.
- [ ] Tüm istemciler (Desktop, Web, Mobile) aynı `myland-core` veri sözleşmesi ve OpenAPI sürümüyle uyumlu olarak `pnpm verify` kapısından geçer.

---

## Yeni Kişisel Hizmet Ekleme Standardı

Faz 2 ve Faz 3'te eklenecek her yeni modül şu 5 katmanı izler:

1. **`crates/myland-core`:** `EntityId` + `created_at` / `updated_at` / `deleted_at` taşıyan domain modeli, doğrulamalı DTO'lar ve `ModuleId` varyantı.
2. **`apps/server`:** Domain port trait'i, application servisi, PostgreSQL migration + in-memory test adaptörü, `/api/v1/<modul>` uç noktaları ve `/api/v1/sync` delta entegrasyonu.
3. **`crates/myland-local`:** SQLite yerel tablo şeması, FTS5 `search_index` eşlemesi ve `OfflineReadOnly` korumalı yazma metodu.
4. **`apps/desktop` (ve `apps/web`):** `Module Registry` kaydı, `@myland/ui` bileşenleriyle oluşturulmuş sayfa ve Dashboard özeti.
5. **Doğrulama:** Rust birim/entegrasyon testleri, FTS5/offline testi ve frontend tip/birim testleri.
