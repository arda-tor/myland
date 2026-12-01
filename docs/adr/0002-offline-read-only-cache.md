# ADR 0002 — SQLite WAL + FTS5 Çevrimdışı Salt-Okunur Önbellek ve Online-Only Yazma Stratejisi

- **Durum:** Kabul Edildi
- **Tarih:** 2026-12-01
- **Kapsam:** `crates/myland-local`, `apps/server` (`/api/v1/sync`), `apps/desktop`

---

## Bağlam

MyLand bir kişisel e-Devlet kontrol merkezidir. Kullanıcı uçakta, trende, zayıf bağlantıda veya VPS bakımdayken dahi kayıtlı belgelerine, notlarına, abonelik tarihlerine ve görev listesine anında ulaşabilmeli ve `Ctrl+K` ile tüm modüllerde tam metin araması yapabilmelidir.

Aynı zamanda yol haritasında (bkz. [roadmap.md](../roadmap.md)) Faz 2'de SvelteKit Web istemcisi ve Faz 3'te Mobil istemci üzerinden VPS'e doğrudan iki yönlü (two-way) erişim planlanmaktadır. Masaüstü istemcisinde çevrimdışı yazma kuyruğu (offline write queue) veya CRDT mekanizması kurmak; silme/güncelleme çakışmaları, finansal bakiye tutarsızlıkları, belge yükleme yarıda kalmaları ve karmaşık birleştirme arayüzleri doğurur.

---

## Karar

MyLand, **Tek Doğruluk Kaynağı (Single Source of Truth) = VPS PostgreSQL** ve **Yerel Önbellek = SQLite WAL + FTS5 Salt-Okunur (Offline Read-Only)** mimarisini benimser.

### 1. Durum Makinesi (`ConnectivityState`)

`crates/myland-local` içindeki `MyLandLocalEngine`, bağlantı durumunu iki açık durumla yönetir:

- **`Online`:** VPS erişilebilir ve kimlik doğrulaması geçerlidir. Okumalar yerel SQLite'tan anında servis edilir; yazmalar önce VPS'e gönderilir.
- **`OfflineReadOnly`:** VPS'e ulaşılamadığında veya ağ hatası alındığında önbellek korunarak otomatik geçilen salt-okunur moddur.

### 2. Okuma ve Evrensel Arama Yolu (Her Zaman Yerel)

- Tüm liste, detay, özet ve arama çağrıları (`list_tasks`, `list_habits`, `list_notes`, `list_transactions`, `list_subscriptions`, `list_documents`, `dashboard_summary`, `universal_search`) doğrudan yerel **SQLite WAL** veritabanından servis edilir.
- `rusqlite` (bundled) ile kurulan `search_index` **FTS5 sanal tablosu**, görevleri, notları, işlemleri, abonelikleri ve belge kayıtlarını indeksleyerek hem çevrimiçi hem çevrimdışı modda milisaniye seviyesinde `Ctrl+K` evrensel araması sağlar.
- WAL (Write-Ahead Logging) modu sayesinde eşzamanlı okuma ve senkronizasyon yazmaları birbirini bloklamaz.

### 3. Yazma Yolu (Yalnızca Online — Strict Guard)

- Tüm yazma işlemleri (`create_*`, `update_*`, `delete_*`, `log_habit`) sıkı biçimde `Online` durumunu zorunlu kılar.
- İstemci `OfflineReadOnly` durumundaysa işlem yerel önbelleğe dokunmadan anında `Err(LocalError::OfflineReadOnly)` döndürür.
- İstemci `Online` durumundaysa:
  1. İstek benzersiz bir `Idempotency-Key` başlığıyla VPS API'sine gönderilir.
  2. Ağ hatası oluşursa motor `OfflineReadOnly` durumuna geçer, yerel önbelleği değiştirmez ve `Err(LocalError::OfflineReadOnly)` döndürür.
  3. VPS başarılı yanıt döndürdüğünde sunucunun ürettiği kanonik kayıt anında yerel SQLite önbelleğine ve FTS5 `search_index` tablosuna işlenir.
- Arayüz (`apps/desktop`) bu kuralı ikinci bir savunma katmanı olarak yansıtır: `StatusBadge` mevcut durumu açıkça gösterir ve çevrimdışı modda oluşturma/düzenleme/silme aksiyonları pasif hâle getirilir.

### 4. Artımlı Delta Senkronizasyon

- `bootstrap()` ve `sync_now()`, yerel `SyncCursor(DateTime<Utc>)` değeriyle `GET /api/v1/sync?since={cursor}` uç noktasını çağırır.
- Sunucu tüm 7 varlık tipi (`tasks`, `habits`, `habit_logs`, `notes`, `transactions`, `subscriptions`, `documents`) için değişen ve soft-delete (`deleted_at`) uygulanmış kayıtları yeni `server_cursor` ile birlikte döndürür.
- Yerel SQLite bu delta paketini tek bir atomik transaction içinde uygular, silinen kayıtları FTS5 indeksinden kaldırır ve `SyncCursor` değerini günceller.

---

## Değerlendirilen Alternatifler

1. **Tam Offline-First + CRDT / Çakışma Çözümleme:** Tek kişilik bir e-Devlet uygulamasında finansal işlemler, abonelikler ve ikili dosyalar (belge PDF'leri) üzerinde CRDT birleştirmesi hem ciddi mühendislik maliyeti hem de sessiz veri bozulması riski taşır. Reddedildi.
2. **Yerel Yazma Kuyruğu (Outbox Pattern) + Last-Write-Wins (LWW):** Web veya Mobil istemcide yapılan güncellemelerin günler sonra bağlanan bir masaüstü tarafından sessizce ezilmesine yol açabilir. Reddedildi.
3. **Önbelleksiz Saf Online Masaüstü Uygulaması:** İnternet yokken kişisel belgelere veya notlara erişimi tamamen engeller ve `Ctrl+K` aramasını ağ gecikmesine bağımlı kılar. Reddedildi.

---

## Sonuçlar ve Ödünleşimler

- **Artıları:**
  - **Sıfır çakışma karmaşıklığı:** Tüm yazmalar sunucuda sıraya girer ve PostgreSQL ACID garantisi altındadır.
  - **Anlık hız ve çevrimdışı erişim:** Okumalar ve FTS5 evrensel araması ağ gecikmesi olmadan çalışır.
  - **v2 Web ve v3 Mobil uyumluluğu:** Gelecekteki tüm istemciler aynı REST + `/api/v1/sync` sözleşmesiyle doğrudan VPS'e yazabilir; istemci-bazlı birleştirme mantığı gerekmez.
  - **Güvenli tekrar deneme:** `Idempotency-Key` sayesinde kararsız bağlantılarda çift kayıt oluşması önlenir.
- **Ödünleşimleri:**
  - Çevrimdışı ortamda yeni görev, not veya harcama oluşturulamaz; kullanıcının bağlantı gelene kadar beklemesi gerekir.
  - Büyük ikili belgelerin (PDF/görsel) kendileri değil üst verileri ve notları varsayılan olarak önbelleklenir (isteğe bağlı dosya önbelleği ileri fazlarda eklenebilir).

---

## Doğrulama Kriterleri

- `crates/myland-local` testleri (`wiremock` + `tempfile` SQLite) şunları kanıtlar:
  1. Delta sync SQLite tablolarını ve FTS5 `search_index` içeriğini doğru doldurur.
  2. VPS erişilemez olduğunda motor `OfflineReadOnly` durumuna geçer; tüm okumalar ve FTS5 araması mevcut önbellekle çalışır, **her** yazma işlemi `Err(LocalError::OfflineReadOnly)` döner ve önbelleği değiştirmez.
  3. VPS tekrar erişilebilir olduğunda yazmalar başarılı olur ve yerel önbelleği anında günceller.
- `apps/desktop` Vitest testleri çevrimdışı modda arayüz istemci katmanının yazmaları engellediğini doğrular.
