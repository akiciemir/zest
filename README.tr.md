<a id="readme-top"></a>

[![Contributors][contributors-shield]][contributors-url]
[![Forks][forks-shield]][forks-url]
[![Stargazers][stars-shield]][stars-url]
[![Issues][issues-shield]][issues-url]
[![License][license-shield]][license-url]

<br />
<div align="center">
  <a href="https://github.com/akiciemir/zest">
    <img src="src/img/logo.svg" alt="Logo" width="80" height="80">
  </a>

  <h3 align="center">zest</h3>

  <p align="center">
    Minimal Windows uygulama başlatıcısı. Win+F, autostart, Start Menu tarama, son açılan 5 uygulama.
    <br />
    <a href="#usage"><strong>Belgelere göz at »</strong></a>
    <br />
    <br />
    <a href="https://github.com/akiciemir/zest/releases/latest">İndir</a>
    &middot;
    <a href="https://github.com/akiciemir/zest/issues/new?labels=bug">Hata Bildir</a>
    &middot;
    <a href="https://github.com/akiciemir/zest/issues/new?labels=enhancement">Özellik İste</a>
    <br />
    <a href="README.md">English</a> | Türkçe
  </p>
</div>

<details>
  <summary>İçindekiler</summary>
  <ol>
    <li><a href="#about-the-project">Proje Hakkında</a><ul><li><a href="#built-with">Kullanılan Teknolojiler</a></li></ul></li>
    <li><a href="#getting-started">Başlarken</a><ul><li><a href="#prerequisites">Gereksinimler</a></li><li><a href="#installation">Kurulum</a></li></ul></li>
    <li><a href="#usage">Kullanım</a></li>
    <li><a href="#roadmap">Yol Haritası</a></li>
    <li><a href="#contributing">Katkı</a></li>
    <li><a href="#license">Lisans</a></li>
    <li><a href="#contact">İletişim</a></li>
    <li><a href="#acknowledgments">Teşekkürler</a></li>
  </ol>
</details>

<a id="about-the-project"></a>

## Proje Hakkında

Kısa süre kullandığım Linux masaüstü ortamlarından sonra Windows’ta olmasını en çok istediğim özellik buydu.

### Özellikler

- Win+F, Geri Bildirim Merkezi yerine zest'i açar.
- Kare pencere, ekranın ortasının biraz üstünde açılır.
- Gizli başlangıç ve Windows autostart.
- Start Menu `.lnk` ve `.url` kısayollarını ve Microsoft Store uygulamalarını arka planda tarama.
- Windows'un gösterdiği ada, kısayolun dosya adına veya Start Menu klasörüne göre arama. Türkçe harf şart değil: `calistir`, `Çalıştır`'ı bulur.
- Son açılan 5 uygulama listenin başında, en yenisi en üstte.
- Her uygulama kendi ikonuyla görünür.
- Yerel Windows kontrolleri: birkaç MB bellek, GPU kullanımı yok.
- Pencere boyutu, renkler, opaklık, always-on-top, saydamlık ve arka plan fotoğrafı için JSON config.
- Tauri yok, webview yok.

<p align="right">(<a href="#readme-top">başa dön</a>)</p>

<a id="built-with"></a>

### Kullanılan Teknolojiler

* [![Rust][Rust-badge]][Rust-url]

<p align="right">(<a href="#readme-top">başa dön</a>)</p>

<a id="getting-started"></a>

## Başlarken

<a id="prerequisites"></a>

### Gereksinimler

- Windows 10 veya Windows 11.
- Rust stable, yalnızca kaynaktan derlerken.

<a id="installation"></a>

### Kurulum

Son sürümü indirir, autostart kaydeder ve zest'i başlatır:

```powershell
irm https://raw.githubusercontent.com/akiciemir/zest/main/install.ps1 | iex
```

Veya klonlanmış depodan derle:

```powershell
.\install.ps1 -FromSource
```

Script önce çalışan zest'i durdurur, `zest.exe` dosyasını `%LOCALAPPDATA%\zest` altına kopyalar, autostart kaydını ekler, Windows Geri Bildirim Merkezi kısayolunu kapatır ve zest'i başlatır. Eski `%USERPROFILE%\.zest` ve `%LOCALAPPDATA%\zest` klasörlerindeki config, geçmiş ve diğer veriler `%USERPROFILE%\.config\aea\.zest` altına taşınır. Seçenekler: `-InstallDir <yol>`, özel depo için `-Token <github token>` (veya `GH_TOKEN`).

#### Kaldırma

```powershell
.\uninstall.ps1
```

zest'i durdurur, autostart kaydını siler, Geri Bildirim Merkezi kısayolunu geri açar, `%LOCALAPPDATA%\zest` ve `%USERPROFILE%\.config\aea\.zest` klasörlerini siler. `%USERPROFILE%\.config\aea\.zest` kalsın istersen `-KeepConfig` ekle. `-InstallDir` ile kurduysan aynı klasörü ver; orada yalnızca `zest.exe`, klasör boş kalırsa klasör de silinir.

#### Derleme ve çalıştırma

```powershell
cargo build --release
.\target\release\zest.exe
```

Elle başlatılınca zest penceresini gösterir. `--background` ile başlatılınca (autostart böyle başlatır) gizli kalır. Aynı anda tek zest çalışır: örneğin Windows Arama'dan yeniden başlatmak çalışan zest'i gösterir. Arama kutusunu açıp kapatmak için Win+F basın. Bir uygulamayı açmak için yukarı ve aşağı ok tuşlarıyla seçip Enter basın veya üzerine tıklayın. Kutuyu gizlemek için Escape basın veya pencerenin dışına tıklayın.

<p align="right">(<a href="#readme-top">başa dön</a>)</p>

<a id="usage"></a>

## Kullanım

### Win+F

Windows, Win+F kısayolunu Geri Bildirim Merkezi için ayırır. zest, `HKCU\Software\Microsoft\Windows\CurrentVersion\Explorer\Advanced` altındaki `DisabledHotkeys` değerine `F` ekler. Explorer bu değeri yalnızca oturum açılışında okur. Değişiklik bir sonraki oturum açılışında veya Explorer yeniden başlatılınca geçerli olur.

O zamana kadar zest, Win+F'i low-level keyboard hook ile yakalar. Hook, `F` tuşunu yalnızca Win basılıyken engeller ve Win bırakılınca Başlat menüsünün açılmasını önler. Win+F normal hotkey olarak kaydolursa hook kurulmaz.

### Config

Config dosyası:

```text
%USERPROFILE%\.config\aea\.zest\config.json
```

Dosya yoksa veya geçersizse zest varsayılanları kullanır ve çökmez. Geçersiz dosyanın neden yok sayıldığı `zest.log` dosyasına yazılır.

```json
{
  "shortcut": "win+f",
  "close_keys": ["escape"],
  "close_on_focus_loss": true,
  "width": 480,
  "height": 480,
  "always_on_top": true,
  "transparent": false,
  "background_color": "#1f1f1f",
  "text_color": "#ffffff",
  "opacity": 0.95,
  "background_image": "C:\\Users\\A\\Pictures\\bg.png",
  "background_image_fit": "stretch"
}
```

`close_keys`, pencereyi gizleyen tuşların listesidir; örneğin `["escape", "f12", "ctrl+w"]`. Tuşlar `ctrl`, `alt` veya `shift` ile birleştirilebilir. Tanınmayan girdiler atlanır; geçerli girdi kalmazsa Escape kullanılır. Listeye tek başına yazılan bir harf artık arama kutusuna yazılamaz. `close_on_focus_loss`, pencerenin dışına tıklayınca veya başka uygulamaya geçince pencereyi gizler; açık kalsın istersen `false` yap. Config değişince zest yeniden başlatılmalıdır.

Pencere her zaman karedir. Kenar uzunluğu `width` ve `height` değerlerinden büyük olanıdır ve `240` ile `1200` arasına sıkıştırılır.

`shortcut` değerleri: `win+f`, `windows+f`, `super+f`, `meta+f`, `cmd+f`. Harf, rakam ve diğer yazı tuşları Ctrl, Alt veya Win ister; tek başına ayarlansalar hiçbir programda yazılamazlardı. Geçersiz shortcut `win+f`'e düşer. Başka bir shortcut ayarlansa da Win+F açık kalır. `background_image_fit` değerleri: `stretch`, `fit`, `fill`, `center`. `opacity` değeri `0.0` ile `1.0` arasına sıkıştırılır. `background_color` ve `text_color` değerleri `#rgb`, `#rrggbb` veya `#rrggbbaa` kabul eder. `background_image` yerel PNG/JPG dosya yoludur; eksik veya geçersiz resim atlanır. `transparent` açıkken pencerenin boş kısımlarına yapılan tıklamalar arkadaki pencereye geçer.

### Veri

```text
%USERPROFILE%\.config\aea\.zest\apps.json
%USERPROFILE%\.config\aea\.zest\icons.bin
%USERPROFILE%\.config\aea\.zest\history.json
%USERPROFILE%\.config\aea\.zest\zest.log
```

`apps.json` taranan uygulama dizinini, `icons.bin` ikonları saklar; ikisi de açılışta hemen hazırdır. Uygulama listesi değişince ve haftada bir yeniden yüklenirler. `history.json` son açılan 5 uygulamanın yollarını saklar. `zest.log` hotkey, hook ve kısayol ayarı hatalarını saklar.

### Autostart

zest kendisini şu anahtara kaydeder:

```text
HKCU\Software\Microsoft\Windows\CurrentVersion\Run
```

Değer adı: `zest`, komut `"<yol>\zest.exe" --background`. Yönetici hakkı gerekmez.

### Testler

```powershell
cargo test
```

<p align="right">(<a href="#readme-top">başa dön</a>)</p>

<a id="roadmap"></a>

## Yol Haritası

- [x] Klavye kancası yedekli Win+F kısayolu
- [x] Start Menu tarama ve son açılan uygulamalar
- [x] Boyut, renk, opaklık ve arka plan resmi için config
- [ ] .exe'ye gömülü ikon

Önerilen özelliklerin (ve bilinen sorunların) tam listesi için [açık issue'lara](https://github.com/akiciemir/zest/issues) bakın.

<p align="right">(<a href="#readme-top">başa dön</a>)</p>

<a id="contributing"></a>

## Katkı

Katkılarınızı bekliyoruz. Önce [CONTRIBUTING.md](CONTRIBUTING.md) dosyasını (İngilizce) okuyun, sonra:

1. Projeyi fork edin
2. Özellik dalınızı açın (`git checkout -b feature/AmazingFeature`)
3. Değişikliklerinizi commit edin (`git commit -m 'feat: add AmazingFeature'`)
4. Dalı push edin (`git push origin feature/AmazingFeature`)
5. Bir Pull Request açın

### En çok katkı verenler:

<a href="https://github.com/akiciemir/zest/graphs/contributors">
  <img src="https://contrib.rocks/image?repo=akiciemir/zest" alt="contrib.rocks image" />
</a>

<p align="right">(<a href="#readme-top">başa dön</a>)</p>

<a id="license"></a>

## Lisans

GPL-3.0 lisansıyla dağıtılır. Ayrıntılar için [`LICENSE.md`](LICENSE.md) dosyasına bakın.

<p align="right">(<a href="#readme-top">başa dön</a>)</p>

<a id="contact"></a>

## İletişim

Emir Akıcı - [akici.is-a.dev](https://akici.is-a.dev) - [@akiciemir](https://github.com/akiciemir)

Proje Bağlantısı: [https://github.com/akiciemir/zest](https://github.com/akiciemir/zest)

<p align="right">(<a href="#readme-top">başa dön</a>)</p>

<a id="acknowledgments"></a>

## Teşekkürler

* [Best-README-Template](https://github.com/othneildrew/Best-README-Template)
* [Img Shields](https://shields.io)

<p align="right">(<a href="#readme-top">başa dön</a>)</p>

[contributors-shield]: https://img.shields.io/github/contributors/akiciemir/zest.svg?style=for-the-badge
[contributors-url]: https://github.com/akiciemir/zest/graphs/contributors
[forks-shield]: https://img.shields.io/github/forks/akiciemir/zest.svg?style=for-the-badge
[forks-url]: https://github.com/akiciemir/zest/network/members
[stars-shield]: https://img.shields.io/github/stars/akiciemir/zest.svg?style=for-the-badge
[stars-url]: https://github.com/akiciemir/zest/stargazers
[issues-shield]: https://img.shields.io/github/issues/akiciemir/zest.svg?style=for-the-badge
[issues-url]: https://github.com/akiciemir/zest/issues
[license-shield]: https://img.shields.io/github/license/akiciemir/zest.svg?style=for-the-badge
[license-url]: https://github.com/akiciemir/zest/blob/main/LICENSE.md
[Rust-badge]: https://img.shields.io/badge/Rust-000000?style=for-the-badge&logo=rust&logoColor=white
[Rust-url]: https://www.rust-lang.org/
