# AffeXDesk

[English](./README.md) · **Türkçe**

**Açık Kaynak Geliştirici & Kurucu Komuta Merkezi** — **Tauri 2**, **Rust**, **React 19**, **TypeScript**, **Three.js (WebGL2)**, **GSAP** ve yerel **SQLite** ile geliştirildi.

[![License: MIT](https://img.shields.io/badge/License-MIT-10b981.svg)](./LICENSE)
[![Tauri 2](https://img.shields.io/badge/Tauri-2.x-38bdf8.svg)](https://v2.tauri.app/)
[![Rust](https://img.shields.io/badge/Rust-Stable-f59e0b.svg)](https://www.rust-lang.org/)
[![React 19](https://img.shields.io/badge/React-19-61dafb.svg)](https://react.dev/)
[![Platforms](https://img.shields.io/badge/Platformlar-macOS%20%7C%20Windows%20%7C%20Linux-71717a.svg)](#kurulum-ve-geliştirme)

> Bulut bağımlılığı sıfır. Sabit kodlanmış kişisel yol sıfır. Cihaz dışına giden telemetri sıfır.  
> Her şey sıkı güvenlik korumaları ve keskin, düz koyu grafit arayüzle tamamen bilgisayarınızda yerel çalışır.

<p align="center">
  <img src="./docs/screenshots/01-boot-hud.png" alt="AffeXDesk Taktik Lidar Açılış HUD ve Canlı Matrix Veri Yağmuru" width="100%" />
</p>

## Görsel Tur

<table>
  <tr>
    <td width="50%">
      <img src="./docs/screenshots/02-overview.png" alt="Komuta Merkezi Genel Bakış" />
      <p align="center"><strong>Komuta Merkezi (Genel Bakış)</strong> — Canlı CPU, RAM, Disk, Termal, Zombi Süreçler ve Geri Kazanılabilir Alanlar</p>
    </td>
    <td width="50%">
      <img src="./docs/screenshots/03-projects.png" alt="Proje Merkezi" />
      <p align="center"><strong>Proje Merkezi</strong> — Çoklu teknoloji tespiti, Git durumu, canlı site uptime kontrolü ve Finder'da açılabilir önbellek etiketleri</p>
    </td>
  </tr>
  <tr>
    <td width="50%">
      <img src="./docs/screenshots/04-disk-analyzer.png" alt="Görsel Disk Analizi" />
      <p align="center"><strong>Görsel Disk Analizi</strong> — Paralel klasör tarayıcı, SVG kategori grafiği ve Hızlı Kazançlar</p>
    </td>
    <td width="50%">
      <img src="./docs/screenshots/05-smart-cleaner.png" alt="Akıllı Sistem Temizleyici" />
      <p align="center"><strong>Akıllı Sistem Temizleyici</strong> — Docker, pnpm, npm, pip, uv, Homebrew ve Xcode için güvenli tek tık temizlik</p>
    </td>
  </tr>
  <tr>
    <td colspan="2" align="center">
      <img src="./docs/screenshots/06-clients-remote.png" alt="Müşteriler ve Sunucusuz Uzak Destek" width="76%" />
      <p align="center"><strong>Müşteriler & Sunucusuz Uzak Destek</strong> — Yerel SQLite CRM ve tek tık RustDesk, AnyDesk, VNC, RDP, SSH başlatıcı</p>
    </td>
  </tr>
</table>

---

## Neden AffeXDesk?

Geliştiriciler ve bağımsız kurucular onlarca yerel repoyu, arkada unutulmuş zombi geliştirme sunucularını, yüzlerce GB'lık gizli önbellekleri (`Docker.raw`, `node_modules`, Rust `target/`, HuggingFace / MLX model ağırlıkları), müşteri uzak destek kimliklerini ve yerel AI araçlarını dağınık terminal pencereleri arasında yönetmek zorunda kalıyor.

**AffeXDesk**, tüm bunları yalnızca **18 MB'lık doğal (native) bir masaüstü komuta merkezinde** birleştirir:

### Temel Modüller

- **Canlı Donanım Telemetrisi & Süreç Kontrolü (`⌘1` / `⌘2`)**
  - Tüm alt sayfalarda sabit üst şeritte canlı CPU, RAM baskısı, disk doluluğu, termal durum ve çalışma süresi.
  - Port tespiti (`lsof` / `netstat`), zombi süreç işaretleme ve korumalı PID kilidiyle güvenli süreç sonlandırma.
- **Çalışma Alanı & Proje Merkezi (`⌘3`)**
  - JS/TS, Rust/Tauri, Python, Go, Java, PHP, Flutter, Swift ve Docker projelerini otomatik tarar.
  - Canlı Git branch, kirli dosya sayısı, son commit, canlı URL sağlık kontrolü ve **yalnızca güvenli önbellek klasörleri** (`node_modules`, `target`, `.next`, `dist`, `.venv`, `__pycache__`) için tek tık temizlik + her klasör etiketinden doğrudan Finder'da açma.
- **Görsel Disk Analizi & Akıllı Sistem Temizleyici (`⌘4`)**
  - Çok iş parçacıklı paralel disk taraması, etkileşimli SVG kategori grafiği, alt klasör gezgini, Hızlı Kazançlar ve macOS Tam Disk Modu.
  - **Akıllı Sistem Temizleyici:** Docker Build Cache, kullanılmayan imajlar, `pnpm store prune`, `npm`, `pip`, `uv`, `brew cleanup --prune=all -s`, Xcode DerivedData, eski güncelleyici kalıntıları, Playwright tarayıcıları ve tarayıcı önbellekleri için kalem bazlı boyut raporu ve Docker kilidi: durmuş konteynerler temizlendiyse volume temizliği yapılmaz.
  - **Yerel AI Model Yöneticisi:** HuggingFace, MLX-Serve ve LM Studio ağırlıklarını tarar; `Aktif`, `Kullanılmıyor` ve `Yarım Kalıntı` olarak sınıflandırır, 2 aşamalı kalıcı silme onayı sunar.
- **Müşteriler & Sunucusuz Uzak Destek (`⌘5`)**
  - Yerel SQLite CRM (`clients` & `client_projects`, `ON DELETE CASCADE`) ve çalışma alanı projeleriyle çift yönlü senkronizasyon.
  - **RustDesk**, **HopToDesk**, **AnyDesk**, **VNC**, **RDP** ve **SSH** için tek tık yerel URI başlatıcı ve kopyalanabilir müşteri davet şablonları.
- **Git / Repolar, Bilgi Bankası & Stüdyo DevOps (`⌘6`–`⌘8`)**
  - Yerel proje oluşturma, GitHub/GitLab entegrasyonu (maskelenmiş IPC tokenları), yerel bilgi bankası arama, `.env` gizli anahtar hijyen tarayıcısı, Docker konteyner yönetimi ve yaratıcı medya önbellek kontrolü.
- **Taktik Lidar Açılış HUD & GSAP Koreografisi (`Three.js WebGL2 + GSAP`)**
  - Arka plandaki gerçek taramalar tamamlanırken çalışan 3B WebGL2 GLSL Lidar ızgarası ve gerçek proje/müşteri isimlerinizle akan canlı Matrix veri yağmuru (tıklayarak veya `ESC` ile anında geçilebilir; kapandığında WebGL belleği tamamen temizlenir).
- **Yerel AI Asistan Çekmecesi (`⌘K`)**
  - OpenAI uyumlu herhangi bir yerel sunucuya (MLX-Serve, Ollama, LM Studio) bağlanır; çevrimdışı yedek aksiyon desteği sunar.

---

## Güvenlik ve Veri Koruma Mimarisi

- **Korumalı Yol Kilidi:** İşletim sistemi kök dizinleri, kullanıcı ana klasörleri (`Desktop`, `Documents`, `Library`, `dev`, `.ssh`, `.gnupg`, `com.docker.docker`, `/opt/homebrew`), symlink'ler ve `.git` klasörleri silme işlemlerinden donanımsal olarak korunur.
- **Allowlist Proje Temizliği:** Proje kartlarındaki temizleme yalnızca yeniden üretilebilir derleme/bağımlılık klasörlerini (`node_modules`, `target`, `.next`, `dist`, `.turbo`, `.venv`, `venv`, `__pycache__`, `.pytest_cache`) hedefler.
- **2 Aşamalı Kalıcı Silme:** Geri alınamaz silme işlemleri her adımda "Vazgeç" butonuna odaklanan iki aşamalı onay penceresi gerektirir.
- **Kapsamlı Temizlik ve Silme:** Proje önbellek temizliği yalnızca kayıtlı çalışma alanlarındaki gerçek projelerin içinde çalışır. Kalıcı silme, tam bu yola bağlı tek kullanımlık bir bilet ister, Git deposu köklerini reddeder ve korumalı yolları büyük/küçük harfe duyarsız karşılaştırır.
- **Öldürmeden Önce Onay:** Odak Modu (Render) önce süreçleri listeler ve yalnızca onayladığınız PID'leri sonlandırır. Süreç kapatılırken başlangıç zamanı yeniden doğrulanır; yeniden kullanılmış bir PID'ye sinyal gitmez.
- **Doğrulanan Ayarlar:** Web arayüzüne güvenilmez. `save_settings` yalnızca bilinen anahtarları kabul eder: IDE adı izin listesinden gelir, Sosyal Merkez ve AI adresleri loopback olmalıdır (uzak AI açık onay ister), GitLab `https` olmalıdır, yönlendirmeler izlenmez.
- **Token'lar İşletim Sistemi Anahtarlığında:** GitHub ve GitLab token'ları SQLite'ta değil, macOS Anahtar Zinciri, Windows Kimlik Bilgisi Yöneticisi veya Linux Secret Service içinde durur. Eski SQLite değerleri ilk açılışta taşınır. Arayüz yalnızca `__CONFIGURED__` görür.
- **Pencere Başına Yetki:** Yüzen HUD penceresi yalnızca `get_system_metrics`, `focus_main_window` ve `set_floating_hud` komutlarını çağırabilir.
- **Sertleştirilmiş Yerel SQLite:** WAL modu, sürümlü şema (`PRAGMA user_version`; daha yeni sürümün veritabanı açılmaz), migrasyon öncesi tutarlı yedek, veritabanı ve `-wal`/`-shm` dosyalarında `0600` izin.
- **Güvenli `git` ve Uptime:** Depo incelemesi fsmonitor ve hook kapalı `git` ile yapılır. Uptime kontrolü localhost ve özel ağ adreslerini, yönlendirmeden sonra dahil, reddeder.
- **Sıkı CSP:** Uzak görsel yok, `base-uri`, `form-action` ve `object-src` `'none'`; bkz. [tauri.conf.json](./src-tauri/tauri.conf.json).

---

## Platform Desteği

| Özellik | macOS | Linux | Windows |
| :--- | :---: | :---: | :---: |
| Telemetri, süreç taraması, projeler, müşteriler, Git, ayarlar | ✅ | ✅ | ✅ |
| Disk analizi | ✅ | ✅ | ✅ |
| Tam Disk Modu (Full Disk Access) | ✅ | ❌ | ❌ |
| Akıllı Sistem Temizleyici | ✅ tüm kalemler | ⚠️ yalnızca ortak kalemler | ⚠️ yalnızca ortak kalemler |
| Edge Equalizer (sistem sesi algılama) | ✅ | ✅ | ❌ |
| Nazik süreç kapatma (SIGTERM) | ✅ | ✅ | ⚠️ zorla sonlandırmaya düşer ve bunu söyler |
| İmzalı kurulum paketi | ❌ henüz yok | ❌ henüz yok | ❌ henüz yok |

Yalnızca macOS'ta çalışan özellikler arayüzde işaretlenir, sessizce boş kalmaz. Sürüm paketleri **imzasızdır**: macOS Gatekeeper ve Windows SmartScreen uyarı verir.

## Ağ Çağrıları

AffeXAI'ye veya herhangi bir analitik servise hiçbir şey gönderilmez. Uygulama yalnızca şunlarla konuşur:

| Hedef | Ne zaman | Not |
| :--- | :--- | :--- |
| `127.0.0.1:49157` (Sosyal Merkez MCP) | Sosyal köprü açıkken | Yalnızca loopback; token `~/.config/sosyal-merkez/mcp.token` dosyasından (Windows'ta `%APPDATA%`) okunur |
| AI sunucunuz (varsayılan `127.0.0.1:11234`) | AI çekmecesi / test | "Uzak AI'a izin ver" işaretlenmedikçe yalnızca loopback |
| `gh` CLI üzerinden GitHub | Git görünümü | `gh` oturumunuzu kullanır |
| GitLab'ınız (yalnızca `https`) | Git görünümü | Token OS anahtarlığından |
| Projelerin canlı URL'leri | Uptime kontrolü | Yalnızca genel adresler |
| Girdiğiniz klon adresleri | Klonlama | `git clone`, `https` veya SSH (`git@`) |

## İsteğe Bağlı Modüller

Bunların hepsi **Ayarlar**'dan açılana kadar kapalıdır:

- **Sosyal Merkez köprüsü:** Yerel Sosyal Merkez MCP sunucunuzun salt okunur panosu.
- **Edge Equalizer:** Sistem sesine tepki verir. macOS'ta şarkı adı için Spotify veya Müzik'e sorar (Otomasyon izni); "Canlı Ritim" modu mikrofonu kullanır. Ses bellekte analiz edilir, kaydedilmez.
- **Arcade (Card Invaders):** Kenar çubuğu alt bilgisinde gizli mini oyun kısayolu.
- **Uzak AI sunucusu:** Bu bilgisayarın dışındaki bir AI adresine izin verir; sohbet içeriği oraya gider.

## Bilgi Bankası Veri Sözleşmesi

**Ayarlar → Bilgi bankası klasörü** alanını, içinde `exports/INDEX.md` bulunan bir dizine yönlendirin. İsteğe bağlı olarak `exports/_index/datasets/*.md` kartları ve `exports/_index/search_hub.py` bulunabilir. Arama, varsa betiği çalıştırır; yoksa kartlar üzerinde yerleşik metin aramasına döner.

---

## Klavye Kısayolları

| Kısayol | İşlev |
| :--- | :--- |
| `⌘1` – `⌘9` *(veya `Alt+1`–`9`)* | Genel Bakış, Süreçler, Projeler, Disk Analizi, Müşteriler, Git, Bilgi Bankası, Stüdyo ve Ayarlar arasında geçiş |
| `⌘K` *(veya `Ctrl+K`)* | AI Asistan Çekmecesini aç/kapat |
| `ESC` | Aktif pencereyi kapat / Açılış HUD'ını atla |

---

## Kurulum ve Geliştirme

### Gereksinimler

- **Node.js** `v20+`
- **Rust** (`rustup` ile kararlı sürüm)
- [Tauri 2](https://v2.tauri.app/start/prerequisites/) platform önkoşulları

### Yerel Çalıştırma

```bash
git clone https://github.com/hazarvolga/AffeXDesk.git
cd AffeXDesk
npm install
npm run tauri dev
```

### Üretim Paketi Derleme

```bash
npm run tauri build
```

### Doğrulama ve Test Paketi

```bash
# TypeScript ve React bileşen testleri (Vitest, 28 test)
npx tsc --noEmit
npx vitest run

# Rust biçim, statik analiz ve testler (114 birim + 4 yetki testi)
cd src-tauri
cargo fmt --check
cargo clippy --all-targets --locked -- -D warnings
cargo test --locked
```

---

## Katkı ve Güvenlik

- Katkılarınızı bekliyoruz! Pull request açmadan önce [CONTRIBUTING.md](./CONTRIBUTING.md) dosyasını inceleyin.
- Bir güvenlik açığı bildirmek için lütfen [SECURITY.md](./SECURITY.md) adımlarını izleyin.

## Lisans

[MIT Lisansı](./LICENSE) ile yayımlanmıştır.
