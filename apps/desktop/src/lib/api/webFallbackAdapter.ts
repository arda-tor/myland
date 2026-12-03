import { daysUntil, toIsoDate, todayIsoDate } from '../utils/dates.js';
import type { Currency } from '../utils/money.js';
import { normalizeFolderPath, validateFolderPath } from '../notes/noteText.js';
import {
  ClientApiError,
  OfflineReadOnlyError,
  type AuthResponse,
  type ConnectivityState,
  type CreateDocumentRequest,
  type CreateHabitLogRequest,
  type CreateHabitRequest,
  type CreateNoteRequest,
  type CreateSubscriptionRequest,
  type CreateTaskRequest,
  type CreateTransactionRequest,
  type CurrencyTotals,
  type DashboardSummary,
  type DocumentRecord,
  type Habit,
  type HabitLog,
  type LoginRequest,
  type MyLandClient,
  type Note,
  type ReminderItem,
  type SearchHit,
  type SetupRequest,
  type Subscription,
  type SyncStatus,
  type Task,
  type Transaction,
  type UpdateDocumentRequest,
  type UpdateHabitRequest,
  type UpdateNoteRequest,
  type UpdateSubscriptionRequest,
  type UpdateTaskRequest,
  type UpdateTransactionRequest,
} from './client.js';

function nextId(prefix: string): string {
  if (typeof crypto !== 'undefined' && typeof crypto.randomUUID === 'function') {
    return crypto.randomUUID();
  }
  return `${prefix}-${Date.now()}-${Math.floor(Math.random() * 100_000)}`;
}

function offsetDate(daysFromToday: number): string {
  const d = new Date();
  d.setHours(0, 0, 0, 0);
  d.setDate(d.getDate() + daysFromToday);
  return toIsoDate(d);
}

/**
 * Produces an ISO date guaranteed to stay inside the current calendar month
 * (clamped between day 1 and today's day of month) so current-month financial
 * summaries never appear empty even on the 1st of a month.
 */
function currentMonthIso(preferredDay: number): string {
  const now = new Date();
  const clampedDay = Math.max(1, Math.min(preferredDay, now.getDate()));
  return toIsoDate(new Date(now.getFullYear(), now.getMonth(), clampedDay));
}

function hoursAgoIso(hours: number): string {
  return new Date(Date.now() - hours * 3_600_000).toISOString();
}

interface CacheState {
  tasks: Task[];
  habits: Habit[];
  habitLogs: HabitLog[];
  notes: Note[];
  transactions: Transaction[];
  subscriptions: Subscription[];
  documents: DocumentRecord[];
}

function createInitialDemoCache(): CacheState {
  const now = new Date().toISOString();
  const habitWalkId = '01950000-0000-7000-8000-000000000101';
  const habitReadId = '01950000-0000-7000-8000-000000000102';
  const habitHydrateId = '01950000-0000-7000-8000-000000000103';

  const makeHabitLogs = (habitId: string, offsets: number[]): HabitLog[] =>
    offsets.map((offset, idx) => ({
      id: `01950000-0000-7000-8000-${habitId.slice(-4)}0000${String(idx + 1).padStart(4, '0')}`,
      habit_id: habitId,
      logged_date: offsetDate(offset),
      created_at: now,
      updated_at: now,
      deleted_at: null,
    }));

  return {
    tasks: [
      {
        id: '01950000-0000-7000-8000-000000000001',
        title: 'Pasaport yenileme randevusu al',
        description:
          'Biyometrik fotoğraf, harç dekontu ve mevcut pasaportla Nüfus Müdürlüğü randevusunu onayla.',
        status: 'in_progress',
        priority: 'high',
        due_date: offsetDate(2),
        created_at: hoursAgoIso(36),
        updated_at: hoursAgoIso(2),
        deleted_at: null,
      },
      {
        id: '01950000-0000-7000-8000-000000000002',
        title: 'Araç kasko tekliflerini karşılaştır',
        description:
          'Üç sigorta şirketinden güncel kasko teminatlarını ve muafiyet koşullarını incele.',
        status: 'todo',
        priority: 'high',
        due_date: offsetDate(5),
        created_at: hoursAgoIso(48),
        updated_at: hoursAgoIso(5),
        deleted_at: null,
      },
      {
        id: '01950000-0000-7000-8000-000000000003',
        title: 'Elektrik ve internet otomatik ödeme kontrolü',
        description: 'Aylık fatura üst limitlerini banka talimat ekranından doğrula.',
        status: 'todo',
        priority: 'medium',
        due_date: offsetDate(8),
        created_at: hoursAgoIso(72),
        updated_at: hoursAgoIso(10),
        deleted_at: null,
      },
      {
        id: '01950000-0000-7000-8000-000000000004',
        title: 'Yıllık kira artış oranını hesapla',
        description: 'TÜİK 12 aylık ortalamaya göre yeni dönem ödeme tablosunu çıkar.',
        status: 'in_progress',
        priority: 'medium',
        due_date: offsetDate(13),
        created_at: hoursAgoIso(90),
        updated_at: hoursAgoIso(6),
        deleted_at: null,
      },
      {
        id: '01950000-0000-7000-8000-000000000005',
        title: 'Sunucu PostgreSQL yedek doğrulaması',
        description: 'Haftalık pg_dump arşivinin ayrı ortamda geri yükleme testi tamamlandı.',
        status: 'done',
        priority: 'low',
        due_date: todayIsoDate(),
        created_at: hoursAgoIso(20),
        updated_at: now,
        deleted_at: null,
      },
      {
        id: '01950000-0000-7000-8000-000000000006',
        title: 'Kışlık araç bakım randevusu',
        description: 'Lastik diş derinliği, antifriz ve silecek kontrolü tamamlandı.',
        status: 'done',
        priority: 'low',
        due_date: offsetDate(-1),
        created_at: hoursAgoIso(60),
        updated_at: now,
        deleted_at: null,
      },
    ],
    habits: [
      {
        id: habitWalkId,
        name: '30 dakika yürüyüş',
        target_per_week: 5,
        active: true,
        created_at: now,
        updated_at: now,
        deleted_at: null,
      },
      {
        id: habitReadId,
        name: 'Teknik okuma',
        target_per_week: 4,
        active: true,
        created_at: now,
        updated_at: now,
        deleted_at: null,
      },
      {
        id: habitHydrateId,
        name: '2L su ve esneme',
        target_per_week: 6,
        active: true,
        created_at: now,
        updated_at: now,
        deleted_at: null,
      },
    ],
    habitLogs: [
      ...makeHabitLogs(habitWalkId, [-13, -12, -10, -9, -7, -6, -5, -4, -2, -1]),
      ...makeHabitLogs(habitReadId, [-12, -10, -8, -5, -4, -3, -2, -1, 0]),
      ...makeHabitLogs(habitHydrateId, [-13, -12, -11, -9, -8, -7, -6, -5, -3, -2, -1]),
    ],
    notes: [
      {
        id: '01950000-0000-7000-8000-000000000301',
        title: 'MyLand VPS Yedekleme Planı',
        folder: 'Altyapı/Sunucu',
        content_markdown: `# Günlük Yedekleme Mimarisi

> [!IMPORTANT] Kritik Kural
> Her yedekleme dosyası sunucudan çıkmadan önce şifrelenir ve SHA-256 özeti doğrulanır.

## Otomatik Akış

- [x] PostgreSQL günlük \`pg_dump\` zamanlayıcısını etkinleştir
- [x] Şifreli arşivi ikincil depolama alanına aktar
- [ ] Aylık tam geri yükleme tatbikatını tamamla

Ayrıntılı kurtarma adımları için [[Sunucu Kurtarma Kontrol Listesi|Kurtarma Rehberi]] ve [[Docker ve Caddy Üretim Notları]] belgelerine bakın. Ağ topolojisi henüz [[Ev Ağ Diyagramı]] notunda taslak bekliyor.

### Yedekleme Komutu

\`\`\`bash
pg_dump --format=custom --no-owner myland | zstd -19 > /backups/myland-$(date +%F).dump.zst
\`\`\`

| Katman | Sıklık | Saklama Süresi |
| --- | --- | --- |
| PostgreSQL | Günlük | 30 gün |
| Belge Kasası | Haftalık | 90 gün |
| Tam İmaj | Aylık | 6 ay |

#sunucu #yedekleme`,
        tags: ['sunucu', 'altyapı', 'yedek'],
        pinned: true,
        created_at: hoursAgoIso(120),
        updated_at: hoursAgoIso(2),
        deleted_at: null,
      },
      {
        id: '01950000-0000-7000-8000-000000000302',
        title: '2026 Kişisel Bütçe Kuralları',
        folder: 'Finans',
        content_markdown: `# 2026 Bütçe Disiplini

> [!TIP] Altın Oran
> Sabit abonelik giderleri aylık net gelirin **%5** sınırının altında tutulmalıdır.

## Gelir Dağılım Planı

| Kalem | Hedef Oran | Not |
| --- | --- | --- |
| Konut ve Faturalar | %32 | [[Kira ve Fatura Takvimi]] üzerinden izlenir |
| Acil Durum Fonu | %20 | Aylık otomatik transfer |
| Yatırım ve Birikim | %25 | Uzun vadeli portföy |
| Günlük Yaşam | %23 | Market, ulaşım, sağlık |

## Aylık Kontrol Listesi

- [x] Sabit abonelik listesini gözden geçir
- [ ] Yıllık alan adı ve sunucu giderlerini [[MyLand VPS Yedekleme Planı]] maliyetleriyle eşleştir
- [ ] [[2027 Vergi Planlaması]] taslağını başlat

#finans #bütçe`,
        tags: ['finans', 'plan'],
        pinned: true,
        created_at: hoursAgoIso(96),
        updated_at: hoursAgoIso(5),
        deleted_at: null,
      },
      {
        id: '01950000-0000-7000-8000-000000000303',
        title: 'Sunucu Kurtarma Kontrol Listesi',
        folder: 'Altyapı/Sunucu',
        content_markdown: `# Acil Kurtarma Prosedürü

> [!WARNING] Kesinti Önceliği
> Önce veri bütünlüğünü doğrula, ardından Caddy TLS sertifikalarını yenile.

## Hızlı Kurtarma Adımları

- [x] Yeni VPS üzerinde Docker Engine ve Compose eklentisini kur
- [x] \`deploy/docker-compose.prod.yml\` dosyasını yükle
- [ ] En son [[MyLand VPS Yedekleme Planı]] arşivini geri yükle
- [ ] \`GET /api/v1/health\` yanıtını doğrula

### Sağlık Kontrolü

\`\`\`bash
curl -fsS https://myland.example.com/api/v1/health | jq .
\`\`\`

İlgili konfigürasyonlar: [[Docker ve Caddy Üretim Notları]] ve [[MyLand Mimari İlkeleri]].`,
        tags: ['sunucu', 'güvenlik', 'altyapı'],
        pinned: false,
        created_at: hoursAgoIso(210),
        updated_at: hoursAgoIso(9),
        deleted_at: null,
      },
      {
        id: '01950000-0000-7000-8000-000000000304',
        title: 'Docker ve Caddy Üretim Notları',
        folder: 'Altyapı',
        content_markdown: `# Üretim Dağıtım Mimarisi

> [!NOTE] Sıfır Bakım TLS
> Caddy reverse proxy, Let's Encrypt sertifikalarını otomatik yeniler ve HTTP/3 destekler.

## Servis Katmanları

- **Caddy**: TLS sonlandırma ve güvenlik başlıkları
- **myland-server**: Rust + Axum 0.8 tek ikili dosya
- **PostgreSQL 16**: Yerel hacim üzerinde WAL günlükleme

## Kontrol Listesi

- [x] Non-root konteyner kullanıcısını doğrula
- [x] Sağlık denetim zaman aşımını 5 saniyeye ayarla
- [ ] Kurtarma provasını [[Sunucu Kurtarma Kontrol Listesi]] ile birleştir

Ayrıca bkz. [[MyLand Mimari İlkeleri|Mimari Kararlar]].`,
        tags: ['altyapı', 'docker', 'sunucu'],
        pinned: false,
        created_at: hoursAgoIso(185),
        updated_at: hoursAgoIso(18),
        deleted_at: null,
      },
      {
        id: '01950000-0000-7000-8000-000000000305',
        title: 'Kira ve Fatura Takvimi',
        folder: 'Finans',
        content_markdown: `# Aylık Sabit Ödeme Takvimi

## Ödeme Günleri

| Gün | Kalem | Yöntem |
| --- | --- | --- |
| Ayın 1'i | Konut Kirası | Otomatik havale |
| Ayın 6'sı | Fiber İnternet | Otomatik kart |
| Ayın 11'i | Hetzner VPS | Sanal kart |
| Ayın 18'i | Bulut Depolama | Sanal kart |

## Kontroller

- [x] Banka fatura üst limitlerini güncelle
- [ ] Yıllık artış döneminde [[Ev Taşınma ve Resmi Bildirim Listesi]] kontrolünü yap

Genel bütçe sınırları için [[2026 Kişisel Bütçe Kuralları]] notuna bakın.`,
        tags: ['finans', 'fatura', 'ev'],
        pinned: false,
        created_at: hoursAgoIso(140),
        updated_at: hoursAgoIso(24),
        deleted_at: null,
      },
      {
        id: '01950000-0000-7000-8000-000000000306',
        title: 'MyLand Mimari İlkeleri',
        folder: 'Projeler',
        content_markdown: `# Çekirdek Mühendislik İlkeleri

> [!TIP] Sadelik İlkesi
> Çevrimdışı salt okunur yerel önbellek, CRDT karmaşıklığı olmadan anında okuma ve FTS5 araması sunar.

## Temel Katmanlar

1. \`myland-core\`: Saf domain modelleri ve tam sayı kuruş aritmetiği
2. \`myland-local\`: SQLite WAL + FTS5 yerel önbellek motoru
3. \`myland-server\`: Altıgen mimarili Rust + Axum + PostgreSQL API

## Yol Haritası

- [x] Sayfa 1: Kişisel Komuta Merkezi kabuğu
- [x] Sayfa 2: 3 panelli Bilgi Kasası ve Graf görünümü
- [ ] Sayfa 3: Finans ve abonelik analitik paneli

Dağıtım detayları için [[Docker ve Caddy Üretim Notları]] ve [[MyLand VPS Yedekleme Planı]] notlarına bakın.

\`\`\`toml
[workspace.lints.clippy]
unwrap_used = "deny"
expect_used = "deny"
panic = "deny"
\`\`\``,
        tags: ['proje', 'rust', 'mimari'],
        pinned: false,
        created_at: hoursAgoIso(110),
        updated_at: hoursAgoIso(14),
        deleted_at: null,
      },
      {
        id: '01950000-0000-7000-8000-000000000307',
        title: 'Ev Taşınma ve Resmi Bildirim Listesi',
        folder: 'Kişisel',
        content_markdown: `# Taşınma ve Resmi İşlemler

## Abonelik ve Adres Devri

- [x] Doğalgaz ve elektrik sayaç fotoğraflarını arşivle
- [x] Fiber internet nakil randevusunu oluştur
- [ ] Nüfus adres kayıt bildirimini e-Devlet üzerinden tamamla
- [ ] Yeni ödeme düzenini [[Kira ve Fatura Takvimi]] tablosuna işle

> [!NOTE] Belge Arşivi
> Islak imzalı sözleşme kopyasını Belge ve Evrak Arşivi modülüne yüklemeyi unutma.`,
        tags: ['ev', 'resmi', 'kişisel'],
        pinned: false,
        created_at: hoursAgoIso(160),
        updated_at: hoursAgoIso(32),
        deleted_at: null,
      },
      {
        id: '01950000-0000-7000-8000-000000000308',
        title: 'Hızlı Başlangıç ve Kasa Rehberi',
        folder: null,
        content_markdown: `# Bilgi Kasası Rehberi

Bu kasa tüm kişisel notlarınızı klasörler, etiketler ve çift yönlü \`[[Wiki-Bağlantı]]\` ağıyla bir arada tutar.

## Öne Çıkan Başlangıç Noktaları

- Teknik altyapı: [[MyLand VPS Yedekleme Planı]] · [[Docker ve Caddy Üretim Notları]]
- Proje tasarımı: [[MyLand Mimari İlkeleri]]
- Mali disiplin: [[2026 Kişisel Bütçe Kuralları]]

> [!TIP] Klavye Akışı
> Editör içinde \`[[\` yazdığınızda otomatik bağlantı menüsü açılır; \`Ctrl+S\` ile anında kaydedebilirsiniz.`,
        tags: ['rehber', 'plan'],
        pinned: false,
        created_at: hoursAgoIso(240),
        updated_at: hoursAgoIso(40),
        deleted_at: null,
      },
    ],
    transactions: [
      // Current calendar month transactions (guarantees non-empty monthly KPI & category breakdown)
      {
        id: '01950000-0000-7000-8000-000000000401',
        kind: 'income',
        amount: { minor_units: 6_850_000, currency: 'TRY' },
        category: 'Maaş',
        description: 'Aylık düzenli gelir',
        occurred_on: currentMonthIso(1),
        created_at: now,
        updated_at: now,
        deleted_at: null,
      },
      {
        id: '01950000-0000-7000-8000-000000000402',
        kind: 'income',
        amount: { minor_units: 1_250_000, currency: 'TRY' },
        category: 'Danışmanlık',
        description: 'Mimari değerlendirme projesi',
        occurred_on: currentMonthIso(3),
        created_at: now,
        updated_at: now,
        deleted_at: null,
      },
      {
        id: '01950000-0000-7000-8000-000000000403',
        kind: 'expense',
        amount: { minor_units: 1_950_000, currency: 'TRY' },
        category: 'Kira',
        description: 'Aylık konut kirası',
        occurred_on: currentMonthIso(1),
        created_at: now,
        updated_at: now,
        deleted_at: null,
      },
      {
        id: '01950000-0000-7000-8000-000000000404',
        kind: 'expense',
        amount: { minor_units: 645_000, currency: 'TRY' },
        category: 'Market',
        description: 'Mutfak ve temel ihtiyaç alışverişi',
        occurred_on: currentMonthIso(2),
        created_at: now,
        updated_at: now,
        deleted_at: null,
      },
      {
        id: '01950000-0000-7000-8000-000000000405',
        kind: 'expense',
        amount: { minor_units: 312_050, currency: 'TRY' },
        category: 'Faturalar',
        description: 'Elektrik, doğalgaz ve su faturaları',
        occurred_on: currentMonthIso(2),
        created_at: now,
        updated_at: now,
        deleted_at: null,
      },
      {
        id: '01950000-0000-7000-8000-000000000406',
        kind: 'expense',
        amount: { minor_units: 248_000, currency: 'TRY' },
        category: 'Sunucu & Yazılım',
        description: 'Bulut yedekleme ve alan adı yenileme',
        occurred_on: currentMonthIso(3),
        created_at: now,
        updated_at: now,
        deleted_at: null,
      },
      {
        id: '01950000-0000-7000-8000-000000000407',
        kind: 'expense',
        amount: { minor_units: 165_000, currency: 'TRY' },
        category: 'Ulaşım',
        description: 'Şehir içi ulaşım ve yakıt',
        occurred_on: currentMonthIso(4),
        created_at: now,
        updated_at: now,
        deleted_at: null,
      },
      {
        id: '01950000-0000-7000-8000-000000000408',
        kind: 'expense',
        amount: { minor_units: 129_000, currency: 'TRY' },
        category: 'Sağlık',
        description: 'Eczane ve diş kontrolü',
        occurred_on: currentMonthIso(5),
        created_at: now,
        updated_at: now,
        deleted_at: null,
      },
      {
        id: '01950000-0000-7000-8000-000000000409',
        kind: 'expense',
        amount: { minor_units: 1_490, currency: 'EUR' },
        category: 'Sunucu & Yazılım',
        description: 'VPS barındırma ve yedek alanı',
        occurred_on: currentMonthIso(1),
        created_at: now,
        updated_at: now,
        deleted_at: null,
      },
      // Previous 3 rolling weeks for rich 4-week cashflow SVG comparison
      {
        id: '01950000-0000-7000-8000-000000000410',
        kind: 'income',
        amount: { minor_units: 1_450_000, currency: 'TRY' },
        category: 'Danışmanlık',
        description: 'Haftalık teknik danışmanlık',
        occurred_on: offsetDate(-8),
        created_at: now,
        updated_at: now,
        deleted_at: null,
      },
      {
        id: '01950000-0000-7000-8000-000000000411',
        kind: 'expense',
        amount: { minor_units: 785_000, currency: 'TRY' },
        category: 'Market',
        description: 'Önceki hafta market ve ev giderleri',
        occurred_on: offsetDate(-9),
        created_at: now,
        updated_at: now,
        deleted_at: null,
      },
      {
        id: '01950000-0000-7000-8000-000000000412',
        kind: 'income',
        amount: { minor_units: 1_800_000, currency: 'TRY' },
        category: 'Proje Geliri',
        description: 'Özel yazılım teslim ödemesi',
        occurred_on: offsetDate(-16),
        created_at: now,
        updated_at: now,
        deleted_at: null,
      },
      {
        id: '01950000-0000-7000-8000-000000000413',
        kind: 'expense',
        amount: { minor_units: 1_120_000, currency: 'TRY' },
        category: 'Faturalar',
        description: 'Dönem faturaları ve araç bakımı',
        occurred_on: offsetDate(-15),
        created_at: now,
        updated_at: now,
        deleted_at: null,
      },
      {
        id: '01950000-0000-7000-8000-000000000414',
        kind: 'income',
        amount: { minor_units: 2_600_000, currency: 'TRY' },
        category: 'Proje Geliri',
        description: 'Aylık bakım sözleşmesi',
        occurred_on: offsetDate(-23),
        created_at: now,
        updated_at: now,
        deleted_at: null,
      },
      {
        id: '01950000-0000-7000-8000-000000000415',
        kind: 'expense',
        amount: { minor_units: 940_000, currency: 'TRY' },
        category: 'Ulaşım',
        description: 'Seyahat ve ulaşım harcamaları',
        occurred_on: offsetDate(-22),
        created_at: now,
        updated_at: now,
        deleted_at: null,
      },
    ],
    subscriptions: [
      {
        id: '01950000-0000-7000-8000-000000000501',
        name: 'Fiber İnternet',
        amount: { minor_units: 59_900, currency: 'TRY' },
        billing_cycle: 'monthly',
        next_renewal_date: offsetDate(6),
        active: true,
        notes: '100 Mbps limitsiz ev paketi',
        created_at: now,
        updated_at: now,
        deleted_at: null,
      },
      {
        id: '01950000-0000-7000-8000-000000000502',
        name: 'Hetzner Bulut Sunucu',
        amount: { minor_units: 899, currency: 'EUR' },
        billing_cycle: 'monthly',
        next_renewal_date: offsetDate(11),
        active: true,
        notes: 'MyLand VPS ana sunucu (CX22)',
        created_at: now,
        updated_at: now,
        deleted_at: null,
      },
      {
        id: '01950000-0000-7000-8000-000000000503',
        name: 'Bulut Depolama 2 TB',
        amount: { minor_units: 18_990, currency: 'TRY' },
        billing_cycle: 'monthly',
        next_renewal_date: offsetDate(18),
        active: true,
        notes: 'Şifreli belge yedeği',
        created_at: now,
        updated_at: now,
        deleted_at: null,
      },
      {
        id: '01950000-0000-7000-8000-000000000504',
        name: 'Kişisel Alan Adı (.dev)',
        amount: { minor_units: 1_450, currency: 'EUR' },
        billing_cycle: 'yearly',
        next_renewal_date: offsetDate(34),
        active: true,
        notes: 'Otomatik DNS yenileme açık',
        created_at: now,
        updated_at: now,
        deleted_at: null,
      },
    ],
    documents: [
      {
        id: '01950000-0000-7000-8000-000000000601',
        title: 'Pasaport Kimlik Belgesi',
        category: 'Kimlik',
        file_name: 'pasaport-tarama.pdf',
        mime_type: 'application/pdf',
        size_bytes: 318_240,
        sha256: '2b81f4d9e0a1c7739e4b12008a6d33f1b50c778e1204c9a11e8f77c09b31a4e2',
        expires_on: offsetDate(14),
        notes: 'Yenileme randevusu öncesi son geçerlilik kontrolü.',
        created_at: now,
        updated_at: now,
        deleted_at: null,
      },
      {
        id: '01950000-0000-7000-8000-000000000602',
        title: 'Kira Sözleşmesi 2026',
        category: 'Sözleşme',
        file_name: 'kira-sozlesmesi-2026.pdf',
        mime_type: 'application/pdf',
        size_bytes: 412_880,
        sha256: '4f3a9c8e12b709c41f78e2309b5169d124a9f0c41e21d9f8a1223b56c7701d9e',
        expires_on: offsetDate(22),
        notes: 'Yıllık yenileme görüşmesi için 30 gün önceden hatırlatma.',
        created_at: now,
        updated_at: now,
        deleted_at: null,
      },
      {
        id: '01950000-0000-7000-8000-000000000603',
        title: 'Araç Kasko Poliçesi',
        category: 'Sigorta',
        file_name: 'kasko-policesi-2026.pdf',
        mime_type: 'application/pdf',
        size_bytes: 528_910,
        sha256: '7e10a5c224d8b90f6631c8d45a7901f22e90b312d448f7c1093a6b2e5d4088c1',
        expires_on: offsetDate(38),
        notes: 'Genişletilmiş kasko + yol yardım teminatı.',
        created_at: now,
        updated_at: now,
        deleted_at: null,
      },
      {
        id: '01950000-0000-7000-8000-000000000604',
        title: 'Dizüstü Bilgisayar Garanti Belgesi',
        category: 'Garanti',
        file_name: 'laptop-garanti.pdf',
        mime_type: 'application/pdf',
        size_bytes: 189_440,
        sha256: '9c1d4b88e2f0a34177b129e044f5c78a12930b61e44d5f809c2b33a7e0f12445',
        expires_on: offsetDate(195),
        notes: '24 ay yetkili servis garantisi.',
        created_at: now,
        updated_at: now,
        deleted_at: null,
      },
    ],
  };
}

/**
 * Browser preview & web fallback adapter.
 *
 * Mirrors the exact Offline Read-Only contract of `MyLandLocalEngine`:
 * - All reads and universal search serve from local cached state offline.
 * - Every write mutation strictly checks connectivity and throws `OfflineReadOnlyError`
 *   without mutating cached state when `connectivity === 'offline_read_only'`.
 */
export class WebFallbackMyLandClient implements MyLandClient {
  readonly runtimeMode = 'web' as const;
  readonly supportsOfflineSimulation = true;

  private cache: CacheState;
  private connectivity: ConnectivityState = 'online';
  private serverUrl: string;
  private authenticated = true;
  private lastCursor: string | null;
  private lastSyncedAt: string | null;

  constructor(options?: { initialOffline?: boolean; serverUrl?: string }) {
    this.cache = createInitialDemoCache();
    this.serverUrl = options?.serverUrl ?? 'http://127.0.0.1:8080';
    this.connectivity = options?.initialOffline ? 'offline_read_only' : 'online';
    const now = new Date().toISOString();
    this.lastCursor = now;
    this.lastSyncedAt = now;
  }

  private ensureOnline(): void {
    if (this.connectivity !== 'online') {
      throw new OfflineReadOnlyError();
    }
  }

  async bootstrap(): Promise<SyncStatus> {
    return this.getSyncStatus();
  }

  async syncNow(): Promise<SyncStatus> {
    if (this.connectivity === 'online') {
      const now = new Date().toISOString();
      this.lastCursor = now;
      this.lastSyncedAt = now;
    }
    return this.getSyncStatus();
  }

  async getSyncStatus(): Promise<SyncStatus> {
    return {
      connectivity: this.connectivity,
      last_cursor: this.lastCursor,
      last_synced_at: this.lastSyncedAt,
      server_url: this.serverUrl,
      authenticated: this.authenticated,
    };
  }

  async setServerUrl(serverUrl: string): Promise<SyncStatus> {
    const trimmed = serverUrl.trim();
    if (!trimmed) {
      throw new ClientApiError('validation_error', 'Sunucu adresi boş olamaz.', 400);
    }
    this.serverUrl = trimmed.replace(/\/+$/, '');
    return this.getSyncStatus();
  }

  async setSimulatedOffline(offline: boolean): Promise<SyncStatus> {
    this.connectivity = offline ? 'offline_read_only' : 'online';
    if (!offline) {
      const now = new Date().toISOString();
      this.lastCursor = now;
      this.lastSyncedAt = now;
    }
    return this.getSyncStatus();
  }

  async setup(req: SetupRequest): Promise<AuthResponse> {
    this.ensureOnline();
    if (!req.email.trim() || !req.display_name.trim() || req.password.length < 12) {
      throw new ClientApiError(
        'validation_error',
        'Geçerli e-posta, ad ve en az 12 karakterlik parola girin.',
        400
      );
    }
    this.authenticated = true;
    const now = new Date().toISOString();
    return {
      tokens: {
        access_token: 'demo-access-token',
        refresh_token: 'demo-refresh-token',
        token_type: 'Bearer',
        expires_in_seconds: 900,
      },
      user: {
        id: nextId('user'),
        email: req.email.trim(),
        display_name: req.display_name.trim(),
        created_at: now,
      },
    };
  }

  async login(req: LoginRequest): Promise<AuthResponse> {
    this.ensureOnline();
    if (!req.email.trim() || !req.password) {
      throw new ClientApiError('validation_error', 'E-posta ve parola gerekli.', 400);
    }
    this.authenticated = true;
    const now = new Date().toISOString();
    return {
      tokens: {
        access_token: 'demo-access-token',
        refresh_token: 'demo-refresh-token',
        token_type: 'Bearer',
        expires_in_seconds: 900,
      },
      user: {
        id: nextId('user'),
        email: req.email.trim(),
        display_name: 'Arda Tor',
        created_at: now,
      },
    };
  }

  async logout(clearLocalCache = false): Promise<void> {
    this.authenticated = false;
    if (clearLocalCache) {
      this.cache = {
        tasks: [],
        habits: [],
        habitLogs: [],
        notes: [],
        transactions: [],
        subscriptions: [],
        documents: [],
      };
    }
  }

  async getDashboardSummary(): Promise<DashboardSummary> {
    const today = todayIsoDate();
    const [yearStr, monthStr] = today.split('-');
    const openTasks = this.cache.tasks.filter((t) => t.status !== 'done').length;
    const completedToday = this.cache.tasks.filter(
      (t) => t.status === 'done' && t.updated_at.slice(0, 10) === today
    ).length;

    const sevenDaysAgo = offsetDate(-6);
    const habitLogsThisWeek = this.cache.habitLogs.filter(
      (log) => log.logged_date >= sevenDaysAgo
    ).length;

    const totalsMap = new Map<Currency, CurrencyTotals>();
    for (const tx of this.cache.transactions) {
      if (tx.occurred_on.startsWith(`${yearStr}-${monthStr}`)) {
        const current = totalsMap.get(tx.amount.currency) ?? {
          currency: tx.amount.currency,
          income_minor_units: 0,
          expense_minor_units: 0,
          net_minor_units: 0,
        };
        if (tx.kind === 'income') {
          current.income_minor_units += tx.amount.minor_units;
        } else {
          current.expense_minor_units += tx.amount.minor_units;
        }
        current.net_minor_units = current.income_minor_units - current.expense_minor_units;
        totalsMap.set(tx.amount.currency, current);
      }
    }

    const upcomingReminders: ReminderItem[] = [];
    for (const task of this.cache.tasks) {
      if (task.status !== 'done' && task.due_date) {
        const diff = daysUntil(task.due_date);
        if (diff !== null && diff <= 14) {
          upcomingReminders.push({
            id: task.id,
            module: 'tasks',
            kind: 'task_due',
            title: task.title,
            due_date: task.due_date,
            days_remaining: diff,
          });
        }
      }
    }
    for (const sub of this.cache.subscriptions) {
      if (sub.active) {
        const diff = daysUntil(sub.next_renewal_date);
        if (diff !== null && diff <= 30) {
          upcomingReminders.push({
            id: sub.id,
            module: 'finance',
            kind: 'subscription_renewal',
            title: sub.name,
            due_date: sub.next_renewal_date,
            days_remaining: diff,
          });
        }
      }
    }
    for (const doc of this.cache.documents) {
      if (doc.expires_on) {
        const diff = daysUntil(doc.expires_on);
        if (diff !== null && diff <= 60) {
          upcomingReminders.push({
            id: doc.id,
            module: 'documents',
            kind: 'document_expiry',
            title: doc.title,
            due_date: doc.expires_on,
            days_remaining: diff,
          });
        }
      }
    }
    upcomingReminders.sort((a, b) => a.due_date.localeCompare(b.due_date));

    const expiringDocs = this.cache.documents.filter((doc) => {
      const diff = daysUntil(doc.expires_on);
      return diff !== null && diff <= 30;
    }).length;

    return {
      open_tasks_count: openTasks,
      completed_tasks_today: completedToday,
      active_habits_count: this.cache.habits.filter((h) => h.active).length,
      habit_logs_this_week: habitLogsThisWeek,
      pinned_notes_count: this.cache.notes.filter((n) => n.pinned).length,
      total_notes_count: this.cache.notes.length,
      monthly_finance: Array.from(totalsMap.values()),
      active_subscriptions_count: this.cache.subscriptions.filter((s) => s.active).length,
      total_documents_count: this.cache.documents.length,
      expiring_documents_count: expiringDocs,
      upcoming_reminders: upcomingReminders,
      generated_at: new Date().toISOString(),
    };
  }

  async universalSearch(query: string, limit = 20): Promise<SearchHit[]> {
    const term = query.trim().toLocaleLowerCase('tr-TR');
    if (!term) {
      return [];
    }
    const hits: SearchHit[] = [];

    for (const task of this.cache.tasks) {
      const hay = `${task.title} ${task.description ?? ''}`.toLocaleLowerCase('tr-TR');
      if (hay.includes(term)) {
        hits.push({
          id: task.id,
          module: 'tasks',
          title: task.title,
          snippet: task.description ?? `Öncelik: ${task.priority}`,
          updated_at: task.updated_at,
        });
      }
    }

    for (const note of this.cache.notes) {
      const hay =
        `${note.title} ${note.folder ?? ''} ${note.content_markdown} ${note.tags.join(' ')}`.toLocaleLowerCase(
          'tr-TR'
        );
      if (hay.includes(term)) {
        hits.push({
          id: note.id,
          module: 'notes',
          title: note.title,
          snippet: note.folder
            ? `${note.folder} · ${note.content_markdown.replace(/\s+/g, ' ').slice(0, 80)}`
            : note.content_markdown.replace(/\s+/g, ' ').slice(0, 96),
          updated_at: note.updated_at,
        });
      }
    }

    for (const tx of this.cache.transactions) {
      const hay = `${tx.category} ${tx.description} ${tx.amount.currency}`.toLocaleLowerCase(
        'tr-TR'
      );
      if (hay.includes(term)) {
        hits.push({
          id: tx.id,
          module: 'finance',
          title: `${tx.category} — ${tx.description}`,
          snippet: `${tx.occurred_on} · ${tx.amount.currency}`,
          updated_at: tx.updated_at,
        });
      }
    }

    for (const sub of this.cache.subscriptions) {
      const hay = `${sub.name} ${sub.notes ?? ''}`.toLocaleLowerCase('tr-TR');
      if (hay.includes(term)) {
        hits.push({
          id: sub.id,
          module: 'finance',
          title: sub.name,
          snippet: sub.notes ?? `Yenileme: ${sub.next_renewal_date}`,
          updated_at: sub.updated_at,
        });
      }
    }

    for (const doc of this.cache.documents) {
      const hay = `${doc.title} ${doc.category} ${doc.file_name} ${doc.notes ?? ''}`.toLocaleLowerCase(
        'tr-TR'
      );
      if (hay.includes(term)) {
        hits.push({
          id: doc.id,
          module: 'documents',
          title: doc.title,
          snippet: `${doc.category} · ${doc.file_name}`,
          updated_at: doc.updated_at,
        });
      }
    }

    return hits.slice(0, limit);
  }

  async listTasks(): Promise<Task[]> {
    return [...this.cache.tasks];
  }

  async createTask(req: CreateTaskRequest): Promise<Task> {
    this.ensureOnline();
    if (!req.title.trim()) {
      throw new ClientApiError('validation_error', 'Görev başlığı boş olamaz.', 400);
    }
    const now = new Date().toISOString();
    const task: Task = {
      id: nextId('task'),
      title: req.title.trim(),
      description: req.description?.trim() ? req.description.trim() : null,
      status: req.status ?? 'todo',
      priority: req.priority ?? 'medium',
      due_date: req.due_date ?? null,
      created_at: now,
      updated_at: now,
      deleted_at: null,
    };
    this.cache.tasks = [task, ...this.cache.tasks];
    return task;
  }

  async updateTask(id: string, req: UpdateTaskRequest): Promise<Task> {
    this.ensureOnline();
    const existing = this.cache.tasks.find((item) => item.id === id);
    if (!existing) {
      throw new ClientApiError('not_found', 'Görev bulunamadı.', 404);
    }
    const updated: Task = {
      ...existing,
      title: req.title !== undefined ? req.title.trim() : existing.title,
      description: req.clear_description
        ? null
        : req.description !== undefined
          ? req.description
          : existing.description,
      status: req.status ?? existing.status,
      priority: req.priority ?? existing.priority,
      due_date: req.clear_due_date
        ? null
        : req.due_date !== undefined
          ? req.due_date
          : existing.due_date,
      updated_at: new Date().toISOString(),
    };
    this.cache.tasks = this.cache.tasks.map((item) => (item.id === id ? updated : item));
    return updated;
  }

  async deleteTask(id: string): Promise<void> {
    this.ensureOnline();
    this.cache.tasks = this.cache.tasks.filter((item) => item.id !== id);
  }

  async listHabits(): Promise<Habit[]> {
    return [...this.cache.habits];
  }

  async listHabitLogs(habitId?: string): Promise<HabitLog[]> {
    if (!habitId) {
      return [...this.cache.habitLogs];
    }
    return this.cache.habitLogs.filter((log) => log.habit_id === habitId);
  }

  async createHabit(req: CreateHabitRequest): Promise<Habit> {
    this.ensureOnline();
    if (!req.name.trim() || req.target_per_week < 1 || req.target_per_week > 7) {
      throw new ClientApiError('validation_error', 'Alışkanlık adı ve 1-7 arası hedef girin.', 400);
    }
    const now = new Date().toISOString();
    const habit: Habit = {
      id: nextId('habit'),
      name: req.name.trim(),
      target_per_week: req.target_per_week,
      active: req.active ?? true,
      created_at: now,
      updated_at: now,
      deleted_at: null,
    };
    this.cache.habits = [...this.cache.habits, habit];
    return habit;
  }

  async updateHabit(id: string, req: UpdateHabitRequest): Promise<Habit> {
    this.ensureOnline();
    const existing = this.cache.habits.find((item) => item.id === id);
    if (!existing) {
      throw new ClientApiError('not_found', 'Alışkanlık bulunamadı.', 404);
    }
    const updated: Habit = {
      ...existing,
      name: req.name !== undefined ? req.name.trim() : existing.name,
      target_per_week: req.target_per_week ?? existing.target_per_week,
      active: req.active ?? existing.active,
      updated_at: new Date().toISOString(),
    };
    this.cache.habits = this.cache.habits.map((item) => (item.id === id ? updated : item));
    return updated;
  }

  async deleteHabit(id: string): Promise<void> {
    this.ensureOnline();
    this.cache.habits = this.cache.habits.filter((item) => item.id !== id);
    this.cache.habitLogs = this.cache.habitLogs.filter((log) => log.habit_id !== id);
  }

  async logHabit(habitId: string, req: CreateHabitLogRequest): Promise<HabitLog> {
    this.ensureOnline();
    const existing = this.cache.habitLogs.find(
      (log) => log.habit_id === habitId && log.logged_date === req.logged_date
    );
    if (existing) {
      return existing;
    }
    const now = new Date().toISOString();
    const log: HabitLog = {
      id: nextId('hlog'),
      habit_id: habitId,
      logged_date: req.logged_date,
      created_at: now,
      updated_at: now,
      deleted_at: null,
    };
    this.cache.habitLogs = [log, ...this.cache.habitLogs];
    return log;
  }

  async listNotes(): Promise<Note[]> {
    return [...this.cache.notes].sort((a, b) => {
      if (a.pinned !== b.pinned) return a.pinned ? -1 : 1;
      return b.updated_at.localeCompare(a.updated_at);
    });
  }

  async createNote(req: CreateNoteRequest): Promise<Note> {
    this.ensureOnline();
    if (!req.title.trim()) {
      throw new ClientApiError('validation_error', 'Not başlığı boş olamaz.', 400);
    }
    if (req.folder) {
      const folderErr = validateFolderPath(req.folder);
      if (folderErr) {
        throw new ClientApiError('validation_error', folderErr, 400);
      }
    }
    const now = new Date().toISOString();
    const note: Note = {
      id: nextId('note'),
      title: req.title.trim(),
      content_markdown: req.content_markdown,
      tags: req.tags.map((t) => t.trim()).filter(Boolean),
      folder: normalizeFolderPath(req.folder),
      pinned: req.pinned ?? false,
      created_at: now,
      updated_at: now,
      deleted_at: null,
    };
    this.cache.notes = [note, ...this.cache.notes];
    return note;
  }

  async updateNote(id: string, req: UpdateNoteRequest): Promise<Note> {
    this.ensureOnline();
    const existing = this.cache.notes.find((item) => item.id === id);
    if (!existing) {
      throw new ClientApiError('not_found', 'Not bulunamadı.', 404);
    }
    if (req.folder) {
      const folderErr = validateFolderPath(req.folder);
      if (folderErr) {
        throw new ClientApiError('validation_error', folderErr, 400);
      }
    }
    const nextFolder = req.clear_folder
      ? null
      : req.folder !== undefined
        ? normalizeFolderPath(req.folder)
        : existing.folder;
    const updated: Note = {
      ...existing,
      title: req.title !== undefined ? req.title.trim() : existing.title,
      content_markdown: req.content_markdown ?? existing.content_markdown,
      tags: req.tags !== undefined ? req.tags.map((t) => t.trim()).filter(Boolean) : existing.tags,
      folder: nextFolder,
      pinned: req.pinned ?? existing.pinned,
      updated_at: new Date().toISOString(),
    };
    this.cache.notes = this.cache.notes.map((item) => (item.id === id ? updated : item));
    return updated;
  }

  async deleteNote(id: string): Promise<void> {
    this.ensureOnline();
    this.cache.notes = this.cache.notes.filter((item) => item.id !== id);
  }

  async listTransactions(): Promise<Transaction[]> {
    return [...this.cache.transactions].sort((a, b) => b.occurred_on.localeCompare(a.occurred_on));
  }

  async createTransaction(req: CreateTransactionRequest): Promise<Transaction> {
    this.ensureOnline();
    if (req.amount.minor_units <= 0) {
      throw new ClientApiError('validation_error', 'Tutar sıfırdan büyük olmalıdır.', 400);
    }
    if (!req.category.trim()) {
      throw new ClientApiError('validation_error', 'Kategori boş olamaz.', 400);
    }
    const now = new Date().toISOString();
    const tx: Transaction = {
      id: nextId('tx'),
      kind: req.kind,
      amount: req.amount,
      category: req.category.trim(),
      description: req.description.trim(),
      occurred_on: req.occurred_on,
      created_at: now,
      updated_at: now,
      deleted_at: null,
    };
    this.cache.transactions = [tx, ...this.cache.transactions];
    return tx;
  }

  async updateTransaction(id: string, req: UpdateTransactionRequest): Promise<Transaction> {
    this.ensureOnline();
    const existing = this.cache.transactions.find((item) => item.id === id);
    if (!existing) {
      throw new ClientApiError('not_found', 'İşlem bulunamadı.', 404);
    }
    const updated: Transaction = {
      ...existing,
      kind: req.kind ?? existing.kind,
      amount: req.amount ?? existing.amount,
      category: req.category !== undefined ? req.category.trim() : existing.category,
      description: req.description !== undefined ? req.description.trim() : existing.description,
      occurred_on: req.occurred_on ?? existing.occurred_on,
      updated_at: new Date().toISOString(),
    };
    this.cache.transactions = this.cache.transactions.map((item) =>
      item.id === id ? updated : item
    );
    return updated;
  }

  async deleteTransaction(id: string): Promise<void> {
    this.ensureOnline();
    this.cache.transactions = this.cache.transactions.filter((item) => item.id !== id);
  }

  async listSubscriptions(): Promise<Subscription[]> {
    return [...this.cache.subscriptions].sort((a, b) =>
      a.next_renewal_date.localeCompare(b.next_renewal_date)
    );
  }

  async createSubscription(req: CreateSubscriptionRequest): Promise<Subscription> {
    this.ensureOnline();
    if (!req.name.trim() || req.amount.minor_units <= 0) {
      throw new ClientApiError('validation_error', 'Abonelik adı ve geçerli tutar girin.', 400);
    }
    const now = new Date().toISOString();
    const sub: Subscription = {
      id: nextId('sub'),
      name: req.name.trim(),
      amount: req.amount,
      billing_cycle: req.billing_cycle,
      next_renewal_date: req.next_renewal_date,
      active: req.active ?? true,
      notes: req.notes?.trim() ? req.notes.trim() : null,
      created_at: now,
      updated_at: now,
      deleted_at: null,
    };
    this.cache.subscriptions = [sub, ...this.cache.subscriptions];
    return sub;
  }

  async updateSubscription(id: string, req: UpdateSubscriptionRequest): Promise<Subscription> {
    this.ensureOnline();
    const existing = this.cache.subscriptions.find((item) => item.id === id);
    if (!existing) {
      throw new ClientApiError('not_found', 'Abonelik bulunamadı.', 404);
    }
    const updated: Subscription = {
      ...existing,
      name: req.name !== undefined ? req.name.trim() : existing.name,
      amount: req.amount ?? existing.amount,
      billing_cycle: req.billing_cycle ?? existing.billing_cycle,
      next_renewal_date: req.next_renewal_date ?? existing.next_renewal_date,
      active: req.active ?? existing.active,
      notes: req.clear_notes ? null : req.notes !== undefined ? req.notes : existing.notes,
      updated_at: new Date().toISOString(),
    };
    this.cache.subscriptions = this.cache.subscriptions.map((item) =>
      item.id === id ? updated : item
    );
    return updated;
  }

  async deleteSubscription(id: string): Promise<void> {
    this.ensureOnline();
    this.cache.subscriptions = this.cache.subscriptions.filter((item) => item.id !== id);
  }

  async listDocuments(): Promise<DocumentRecord[]> {
    return [...this.cache.documents];
  }

  async createDocument(req: CreateDocumentRequest): Promise<DocumentRecord> {
    this.ensureOnline();
    if (!req.title.trim() || !req.category.trim()) {
      throw new ClientApiError('validation_error', 'Belge başlığı ve kategori zorunludur.', 400);
    }
    const now = new Date().toISOString();
    const doc: DocumentRecord = {
      id: nextId('doc'),
      title: req.title.trim(),
      category: req.category.trim(),
      file_name: req.file_name?.trim() || 'kayit.pdf',
      mime_type: req.mime_type?.trim() || 'application/pdf',
      size_bytes: 0,
      sha256: 'yerel-metadata-kaydi',
      expires_on: req.expires_on ?? null,
      notes: req.notes?.trim() ? req.notes.trim() : null,
      created_at: now,
      updated_at: now,
      deleted_at: null,
    };
    this.cache.documents = [doc, ...this.cache.documents];
    return doc;
  }

  async updateDocument(id: string, req: UpdateDocumentRequest): Promise<DocumentRecord> {
    this.ensureOnline();
    const existing = this.cache.documents.find((item) => item.id === id);
    if (!existing) {
      throw new ClientApiError('not_found', 'Belge bulunamadı.', 404);
    }
    const updated: DocumentRecord = {
      ...existing,
      title: req.title !== undefined ? req.title.trim() : existing.title,
      category: req.category !== undefined ? req.category.trim() : existing.category,
      expires_on: req.clear_expires_on
        ? null
        : req.expires_on !== undefined
          ? req.expires_on
          : existing.expires_on,
      notes: req.clear_notes ? null : req.notes !== undefined ? req.notes : existing.notes,
      updated_at: new Date().toISOString(),
    };
    this.cache.documents = this.cache.documents.map((item) => (item.id === id ? updated : item));
    return updated;
  }

  async deleteDocument(id: string): Promise<void> {
    this.ensureOnline();
    this.cache.documents = this.cache.documents.filter((item) => item.id !== id);
  }
}
