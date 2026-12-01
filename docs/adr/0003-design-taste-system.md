# ADR 0003 — Design-Taste (tasteskill 2.5.1) Anti-Slop Tasarım Sistemi

- **Durum:** Kabul Edildi
- **Tarih:** 2026-12-01
- **Kapsam:** `packages/ui` (`@myland/ui`), `apps/desktop` (`@myland/desktop`), gelecekteki `apps/web`

---

## Bağlam

MyLand her gün açılan, görev, not, finans ve resmi belge takibi yapılan bir kontrol merkezidir. Son dönemdeki birçok yapay zekâ üretimi web/masaüstü arayüzü ("AI-slop"); neon mor/lavanta vurgular, şeffaf cam efektleri (`backdrop-filter: blur`), iç içe geçmiş kart yığınları, düşük kontrastlı gri-üzeri-gri metinler ve dikkat dağıtan animasyonlar nedeniyle uzun süreli kullanımda yorgunluk ve güvensizlik yaratır.

MyLand'in görsel dili; sakin, yüksek kontrastlı, öngörülebilir, klavye dostu ve tek bir tutarlı token sistemiyle yönetilen bir mühendislik kalitesine sahip olmalıdır.

---

## Karar

`@myland/ui` tasarım sistemi ve onu kullanan tüm istemci ekranları **`design-taste-frontend` (tasteskill 2.5.1)** kurallarına sıkı biçimde uyar. Tüm renk, tipografi, boşluk, köşe yarıçapı ve hareket değerleri `packages/ui/src/styles/` (`tokens.css`, `base.css`, `motion.css`, `index.css`) içinde tek merkezde tanımlanır.

### 1. Renk ve Kontrast Disiplini

- **Sıfır Mor / Lavanta Yasağı:** OKLCH renk açısı `270°–330°` aralığına düşen hiçbir renk (mor/eflatun/lavanta vurgu, ton, kenarlık veya gradient) sistemde kullanılamaz.
- **%90–95 Nötr Yüzeyler ve Saf Siyah Yasağı:** Hiçbir yüzey veya metinde `#000` / `#000000` kullanılmaz.
- **İki Tema (`data-theme`):**
  - **`dark` (varsayılan — evening grade):** Ana zemin `#0b0c0e`, ikincil zemin `#111316`, kart yüzeyi `#15171b`, ana metin `#eceef1` (`>= 7:1` kontrast), yardımcı metin `#9aa1ad` (`>= 4.5:1` kontrast).
  - **`light`:** Ana zemin `#f4f4f2`, ikincil zemin `#eaeae6`, kart yüzeyi `#ffffff`, ana metin `#141517` (`>= 7:1` kontrast), yardımcı metin `#525760` (`>= 4.5:1` kontrast).
- **Tek Odak Vurgusu (`--action`):** Kobalt / çelik mavisi (`#3b82f6` koyu temada, `#1d4ed8` açık temada — ~220°–255° hue). Yalnızca birincil buton, odak halkası, bağlantılar ve aktif durum işaretleri için kullanılır; buton etiketi `>= 4.5:1`, zemin üstü ayrışma `>= 3:1` kontrast şartını sağlar.
- **Anlamsal Durum Tonları:** Yalnızca gerçek veri/durum göstergelerinde (Online/Offline, gelir/gider, yaklaşan belge süresi) sakin, neon olmayan tonlar kullanılır: zümrüt `#1f8a5b`, kehribar `#b7791f`, koyu kırmızı `#c53030`.

### 2. Geometri, Boşluk ve Katman Sınırı

- **Keskin Köşe Ölçeği (`data-radius="sharp"`):** `--r-sm: 4px`, `--r-md: 6px`, `--r-lg: 8px`, `--r-btn: 6px`.
- **Tek Boşluk Ölçeği:** `--s-1: 4px` ile `--s-8: 64px` arasındaki tekil aralık sistemi her kenar boşluğu ve boşluk (`gap`/`padding`) için kullanılır.
- **En Fazla 2 Kutu Katmanı (Max 2 Box Nesting):** En fazla `kart -> içerik` derinliğine izin verilir. Kart içinde kart, `backdrop-filter: blur` (glassmorphism), yüzen bulanık hap başlıklar ve dekoratif gölge yığınları yasaktır. Kartlar `1px` ince kenarlıkla (hairline) ve en az `24px` iç boşlukla ayrılır.

### 3. Tipografi ve Sayısal Netlik

- **Okunabilir Boyut Alt Sınırları:** Gövde, liste ve kart metinleri en az `16px`; etiketler, tarih ve meta veriler en az `13px`. **Sistemin hiçbir yerinde 13px altı metin kullanılmaz.**
- **Cümle Düzeni ve Temiz Kopya:** Tüm başlıklar, butonlar ve etiketler Türkçe cümle düzeninde (sentence case) ve sade bir dille yazılır; tamamı büyük harf (all-caps) etiketler veya doldurma ("AI-slop") metinler kullanılmaz.
- **Sayısal Hizalama:** Tüm finansal tutarlar, tarihler ve özet sayaçları `font-variant-numeric: tabular-nums` ile hizalanır.
- **Yazı Tipi Yığını:** Temiz sistem / Inter / IBM Plex sans-serif yığını.

### 4. Etkileşim, Erişilebilirlik ve Sessiz Hareket (`motion.css`)

- **44px Minimum Hedef Boyutu:** Tüm butonlar (`primary` ve `secondary` — yalnızca iki stil), girdi alanları (`44–48px`) ve etkileşimli öğeler en az `44px` yüksekliğindedir.
- **Form ve Klavye Erişilebilirliği:** Her girdi alanı görünür `<label for>` etiketi, `aria-invalid` ve `aria-describedby` ile bağlı alan düzeyinde hata mesajı taşır. `:focus-visible` halkası (`2px solid var(--action)`) gecikmesiz (transition olmadan) görünür. `Modal` ve `CommandPalette` (`Ctrl+K`) tam klavye navigasyonu (`Up`/`Down`/`Enter`/`Escape`) destekler.
- **Sessiz Mikro-Etkileşimler:**
  - Süreler: `--m-in: 150ms`, `--m-out: 120ms`, `--m-press: 90ms`, eğri `--ease: cubic-bezier(.2, .8, .2, 1)`.
  - Butonlar hover'da `1px` yükselir, basıldığında `1px` iner ve `scale(0.985)` uygular.
  - Tıklanabilir/etkileşimli kartlar hover'da `2px` yükselir; statik bilgi kartları `.m-nolift` ile sabit kalır.
  - 3D tilt, otomatik kayan karuseller ve scroll-reveal animasyonları yasaktır.
  - `@media (prefers-reduced-motion: reduce)` kuralı tüm hareketleri güvenli biçimde devre dışı bırakır.

---

## Değerlendirilen Alternatifler

1. **Hazır Ağır Bileşen Kütüphanesi (Material / Ant / Chakra benzeri):** Varsayılan stilleri ezmek maliyetli, paket boyutu yüksek ve anti-slop kurallarıyla (köşe, gölge, vurgu, katman) çelişme eğiliminde. Reddedildi.
2. **Sadece Utility CSS (Token Disiplini Olmadan):** Her ekranda keyfi renk, yarıçap ve boşluk sapmasına yol açtığı için reddedildi.

---

## Sonuçlar ve Ödünleşimler

- **Artıları:**
  - Desktop (v1), Web (v2) ve gelecekteki tüm modüller tek bir `@myland/ui` tasarım diliyle tutarlı görünür.
  - Yüksek kontrast, 44px hedefler ve klavye odaklı etkileşimler günlük kullanımda hız ve konfor sağlar.
  - Tasarım kuralları yalnızca dokümanda kalmaz; otomatik testlerle kod tabanında denetlenir.
- **Ödünleşimleri:**
  - Her yeni bileşen `@myland/ui` içinde sıfırdan erişilebilirlik ve hareket kurallarına uygun olarak yazılır.

---

## Doğrulama Kriterleri

- `packages/ui/src/__tests__/tokens.test.ts` Vitest paketi şunları otomatik doğrular:
  - CSS dosyalarında mor/lavanta renk (OKLCH 270–330° veya karşılık gelen hex/rgb/hsl) bulunmadığını,
  - Tüm zorunlu zemin, metin, vurgu, köşe, boşluk ve hareket token'larının tanımlı olduğunu,
  - `@media (prefers-reduced-motion: reduce)` desteğinin bulunduğunu.
- QA denetimi `packages/ui` ve `apps/desktop` genelinde saf `#000`, `backdrop-filter: blur`, 13px altı font, 44px altı buton ve görünür `<label>` eksikliğini kontrol eder.
