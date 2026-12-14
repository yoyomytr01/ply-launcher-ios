<div align="center">

<img src="src-tauri/icons/icon.png" alt="Ply Launcher" width="112" height="112">

# Ply Launcher <sub>(iOS)</sub>

**iPhone ve iPad için Tauri 2 + Rust + TypeScript tabanlı Minecraft NeoForge launcher iskeleti**

[![Version](https://img.shields.io/github/v/release/yoyomytr01/ply-launcher-ios?style=flat-square)](https://github.com/yoyomytr01/ply-launcher-ios/releases)
[![Downloads](https://img.shields.io/github/downloads/yoyomytr01/ply-launcher-ios/total?style=flat-square)](https://github.com/yoyomytr01/ply-launcher-ios/releases)
[![Platform](https://img.shields.io/badge/platform-iOS%20%7C%20iPadOS-lightgrey?style=flat-square)](#)
[![Stack](https://img.shields.io/badge/stack-Tauri%202%20%2B%20Rust%20%2B%20TypeScript-blue?style=flat-square)](https://tauri.app)
[![Minecraft](https://img.shields.io/badge/minecraft-1.21.1-green?style=flat-square)](#)

**Diğer Platformlar:** [Windows](https://github.com/yoyomytr01/ply-launcher) • [Linux / Arch](https://github.com/yoyomytr01/ply-launcher-linux) • [Android](https://github.com/yoyomytr01/ply-launcher-android)

</div>

> **Ply Launcher (iOS)**, Windows ve Linux sürümleriyle aynı Tauri 2 iskeletini kullanan, iPhone/iPad üzerinde çalışacak şekilde uyarlanmış bir launcher projesidir: hesap yönetimi, haberler, sunucu durumu ve modpack senkronizasyonu mantığı bu iskelette yer alır. iOS derlemesi bir **macOS + Xcode** ortamı gerektirir; ayrıca iOS'un sandbox/JIT kısıtları nedeniyle Java tabanlı Minecraft çalıştırma konusu bu iskeletin kapsamı dışında dürüstçe belgelenmiştir (aşağıdaki sınırlama bölümüne bakınız).

---

## ⚠️ Önemli Platform Sınırlaması

Bu repo, diğer Ply Launcher sürümleriyle aynı launcher iskeletini iOS'a taşır; ancak iki önemli gerçeği bilerek kullanınız:

1. **IPA derlemesi yalnızca macOS'ta yapılır.** Tauri'nin iOS hedefi Xcode gerektirir. Bu repoda (Windows ortamında üretilmiş bir IPA bulunmaz); `.ipa` çıktısı kendi Mac'inizde aşağıdaki adımlarla üretilir.
2. **iOS'ta Java / JIT kısıtı vardır.** Minecraft (Java) doğası gereği JIT derlemesi ve alt süreç (spawn) ister; iOS sandbox'ı bunları kısıtlar. Android sürümündeki gibi PojavLauncher tabanlı bir JIT'li çalışma, iOS'ta aynı şekilde mümkün değildir ve bu iskelet bunu vaat etmez. Launcher; hesap, haber, sunucu durumu ve yapılandırma yönetimini sunar — oyun çalıştırma tarafı iOS runtime kısıtlarına göre ayrıca ele alınmalıdır.

---

## ✨ Özellikler

- 🎮 **Minecraft 1.21.1 + NeoForge 21.1.243** hedefli launcher iskeleti
- 👤 **Hesap desteği:** Çevrimdışı (offline) giriş + Microsoft cihaz kodu (device code) girişi
- 📦 **Create: Fly High 4.0.0** gömülü modpack yapısı (`.mrpack` dosyası repo boyutunu şişirmemek için `.gitignore`'dadır; bkz. aşağıda)
- 📰 **Haber akışı** ve **sunucu durumu** (`acted-tumor.tun.ply.gg` hızlı oyun bağlantısı varsayılanı)
- ⚙️ **Yapılandırılabilir ayarlar:** sunucu adresi, sürüm, RAM, Microsoft Client ID, modpack/haber/güncelleme URL'leri
- 🦀 **Tauri 2 + Rust backend / TypeScript frontend** — Windows ve Linux sürümleriyle paylaşılan kod tabanı
- 📱 **Mobil giriş noktası hazır:** `#[cfg_attr(mobile, tauri::mobile_entry_point)]` ve iOS ikon seti

---

## 📥 Derleme (macOS gerekir)

### Sistem Gereksinimleri

| Gereksinim | Not |
|---|---|
| macOS 14+ | Xcode'un çalışması için |
| Xcode 15+ | `src-tauri/gen/apple` proje üretimi ve imzalama için |
| Rust (stable) | `rustup` ile + iOS hedefleri (aşağıda) |
| Node.js 20+ | Vite + Tauri CLI için |
| Apple ID | İmzalama için (ücretsiz hesap da olur, aşağıdaki sınırlara bakınız) |

### Adımlar

```bash
git clone https://github.com/yoyomytr01/ply-launcher-ios.git
cd ply-launcher-ios

# Node bağımlılıkları
npm install

# Rust iOS hedefleri
rustup target add aarch64-apple-ios aarch64-apple-ios-sim

# iOS projesini üret (bir kez; src-tauri/gen/apple oluşur)
npm run ios:init

# Cihaza/simülatöre geliştirme çalıştırması
npm run ios:dev

# Release derlemesi (.app / .ipa)
npm run ios:build
```

Çıktılar `src-tauri/gen/apple/build/` altında üretilir. İmzalama adımı için üretilen Xcode projesinde **Signing & Capabilities** bölümünden kendi **Team** hesabınızı seçiniz.

> **Windows'tan doğrulama (yapıldı):** Frontend derlemesi (`npm run build`) ve Rust kontrolü (`cargo check`) Windows'ta başarıyla çalışıyor. Ancak `tauri ios` alt komutları Windows'taki Tauri CLI'da yoktur (`error: unrecognized subcommand 'ios'`) — Xcode projesi üretimi ve IPA derlemesi **macOS** gerektirir.
>
> **Alternatif:** Repodaki **Actions → "iOS Build (Manuel)"** workflow'unu elle tetiklerseniz GitHub'ın macOS runner'ında `ios init` + imzasız IPA derlemesi denenir ve `.ipa` artifact olarak indirilebilir (ilk koşu deneme niteliğindedir).

### İmzalı Kurulum Notları

- Ücretsiz Apple ID ile provisioning: aynı anda sınırlı sayıda uygulama ve 7 günlük sertifika geçerlilik süresi vardır.
- Kendi imzanızla ürettiğiniz `.ipa` dosyasını geliştirici hesabı olmadan yüklemek için **AltStore** veya **SideStore** gibi araçlar kullanılabilir (cihazda bu araçların kurulu olması gerekir).
- App Store dağıtımı için ücretli Apple Developer Programı ve App Review süreci gerekir.

---

## ⚙️ Yapılandırma

Varsayılan ayarlar `src-tauri/src/config.rs` içindedir; örnek şablon: [`config.example.json`](config.example.json).

| Alan | Açıklama |
|---|---|
| `server_address` | Hızlı oyun sunucusu (varsayılan: `acted-tumor.tun.ply.gg`) |
| `minecraft_version` / `loader` / `loader_version` | `1.21.1` / `neoforge` / `21.1.243` |
| `ram_mb` | iOS bellek sınırları nedeniyle varsayılan **3072** |
| `microsoft_client_id` | Microsoft girişi için Azure uygulama Client ID (bkz. Windows deposundaki Azure adımları) |
| `modpack_url` | Varsayılan: `bundled:create-fly-high` (gömülü modpack) |
| `news_url` / `update_url` | Uzak haber/güncelleme manifest URL'leri (`news.example.json`, `update.example.json`) |

Uygulama verileri `dirs` crate'inin `data_dir()` yolunun altında `PlyLauncher` klasöründe tutulur (iOS'ta uygulama sandbox'ı içindeki Application Support).

> **Not:** 76 MB'lık `create-fly-high-4.0.0.mrpack` dosyası repo boyutunu büyütmemek için repoya dahil değildir (`*.mrpack` gitignore'ladır). Gömülü modpack ile derlemek için dosyayı `src-tauri/resources/` altına koyup `tauri.conf.json` içindeki `bundle.resources` alanını yeniden etkinleştiriniz.

---

## 🗂️ Proje Yapısı

```text
ply-launcher-ios/
├── index.html                  # Frontend giriş sayfası
├── package.json                # npm scriptleri (dev / ios:init / ios:dev / ios:build)
├── config.example.json         # Yapılandırma şablonu
├── modpack.example.json        # Harici modpack manifest şablonu
├── news.example.json           # Haber manifesti şablonu
├── update.example.json         # Güncelleme manifesti şablonu
├── public/
│   └── logo.svg
├── src/
│   ├── main.ts                 # Arayüz mantığı (hesap, haber, modpack)
│   └── styles.css
└── src-tauri/
    ├── Cargo.toml              # Rust crate (ply-launcher-ios)
    ├── tauri.conf.json         # Tauri yapılandırması (identifier: com.plylauncher.ios)
    ├── build.rs
    ├── capabilities/
    ├── icons/                  # png + ios + android ikon setleri
    ├── resources/              # (.mrpack buraya; repoda yok)
    └── src/
        ├── lib.rs              # Komutlar + mobile_entry_point
        ├── main.rs
        ├── accounts.rs         # Hesap saklama
        ├── auth.rs             # Microsoft device-code OAuth
        ├── config.rs           # Yapılandırma
        ├── game.rs             # Oyun başlatma mantığı (iOS kısıtlarına bakınız)
        ├── java.rs             # Java algılama
        ├── modpack.rs          # Modpack senkronizasyonu
        ├── news.rs             # Haber akışı
        ├── updater.rs          # Güncelleme denetimi
        └── util.rs             # Veri yolları / yardımcılar
```

---

## 📝 Notlar ve Krediler

- Bu proje, PC sürümlerindeki Tauri iskeletinin iOS uyarlamasıdır; Android sürümündeki PojavLauncher tabanlı Java çalışma zamanı bu iskelete dahil değildir (iOS JIT kısıtı).
- Minecraft, NeoForge ve modpack içerikleri ilgili sahiplerine aittir. Create: Fly High modpack'i kendi yazarlarının lisans koşullarıyla kullanılır.
- Tauri 2, Rust ve TypeScript topluluklarına teşekkürler.

---

## 🐛 Sorun Bildirimi

Hata ve öneriler için [Issues](https://github.com/yoyomytr01/ply-launcher-ios/issues) sayfasını kullanınız. Derleme hatalarında Xcode sürümünüzü ve `xcodebuild -version` çıktısını ekleyiniz.

---

<div align="center">

**Ply Launcher** — [Windows](https://github.com/yoyomytr01/ply-launcher) • [Linux / Arch](https://github.com/yoyomytr01/ply-launcher-linux) • [Android](https://github.com/yoyomytr01/ply-launcher-android) • [iOS](https://github.com/yoyomytr01/ply-launcher-ios)

</div>
