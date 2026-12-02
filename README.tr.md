<p align="center"><img src="src/img/logo.svg" width="96" alt="zest logo"></p>
<h1 align="center">zest</h1>
<p align="center">Minimal Windows uygulama başlatıcısı. Win+F, autostart, Start Menu tarama, son 5 arama.</p>
<p align="center"><a href="README.md">English</a> | Türkçe</p>

---

Kısa süre kullandığım Linux masaüstü ortamlarından sonra Windows’ta olmasını en çok istediğim özellik buydu.

## Özellikler

- Win+F, Geri Bildirim Merkezi yerine zest'i açar.
- Kare pencere, ekranın ortasının biraz üstünde açılır.
- Gizli başlangıç ve Windows autostart.
- Start Menu `.lnk` ve `.url` kısayollarını arka planda tarama.
- Uygulama adına veya Start Menu klasörüne göre arama, son 5 arama.
- Sonuç yoksa Enter ile boş olmayan query yine history'ye kaydedilir.
- Pencere boyutu, renkler, opaklık, always-on-top, saydamlık ve arka plan fotoğrafı için JSON config.
- Tauri yok, webview yok.

## Gereksinimler

- Windows 10 veya Windows 11.
- Rust stable, yalnızca kaynaktan derlerken.

## Kurulum

Son sürümü indirir, autostart kaydeder ve zest'i başlatır:

```powershell
irm https://raw.githubusercontent.com/akiciemir/zest/main/install.ps1 | iex
```

Veya klonlanmış depodan derle:

```powershell
.\install.ps1 -FromSource
```

Script önce çalışan zest'i durdurur, `zest.exe` dosyasını `%LOCALAPPDATA%\zest` altına kopyalar, autostart kaydını ekler, Windows Geri Bildirim Merkezi kısayolunu kapatır ve zest'i başlatır. Eski `%USERPROFILE%\.zest` ve `%LOCALAPPDATA%\zest` klasörlerindeki config, geçmiş ve diğer veriler `%USERPROFILE%\.config\aea\.zest` altına taşınır. Seçenekler: `-InstallDir <yol>`, özel depo için `-Token <github token>` (veya `GH_TOKEN`).

## Kaldırma

```powershell
.\uninstall.ps1
```

zest'i durdurur, autostart kaydını siler, Geri Bildirim Merkezi kısayolunu geri açar, `%LOCALAPPDATA%\zest` ve `%USERPROFILE%\.config\aea\.zest` klasörlerini siler. `%USERPROFILE%\.config\aea\.zest` kalsın istersen `-KeepConfig` ekle.

## Derleme ve çalıştırma

```powershell
cargo build --release
.\target\release\zest.exe
```

Elle başlatılınca zest penceresini gösterir. `--background` ile başlatılınca (autostart böyle başlatır) gizli kalır. Aynı anda tek zest çalışır: örneğin Windows Arama'dan yeniden başlatmak çalışan zest'i gösterir. Arama kutusunu açıp kapatmak için Win+F basın. Seçilen uygulamayı başlatmak için Enter basın. Kutuyu gizlemek için Escape basın veya pencerenin dışına tıklayın.

## Win+F

Windows, Win+F kısayolunu Geri Bildirim Merkezi için ayırır. zest, `HKCU\Software\Microsoft\Windows\CurrentVersion\Explorer\Advanced` altındaki `DisabledHotkeys` değerine `F` ekler. Explorer bu değeri yalnızca oturum açılışında okur. Değişiklik bir sonraki oturum açılışında veya Explorer yeniden başlatılınca geçerli olur.

O zamana kadar zest, Win+F'i low-level keyboard hook ile yakalar. Hook, `F` tuşunu yalnızca Win basılıyken engeller ve Win bırakılınca Başlat menüsünün açılmasını önler. Win+F normal hotkey olarak kaydolursa hook kurulmaz.

## Config

Config dosyası:

```text
%USERPROFILE%\.config\aea\.zest\config.json
```

Dosya yoksa veya geçersizse zest varsayılanları kullanır ve çökmez.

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

`shortcut` değerleri: `win+f`, `windows+f`, `super+f`, `meta+f`, `cmd+f`. Geçersiz shortcut `win+f`'e düşer. Başka bir shortcut ayarlansa da Win+F açık kalır. `background_image_fit` değerleri: `stretch`, `fit`, `fill`, `center`. `opacity` değeri `0.0` ile `1.0` arasına sıkıştırılır. `background_color` ve `text_color` değerleri `#rgb`, `#rrggbb` veya `#rrggbbaa` kabul eder. `background_image` yerel PNG/JPG dosya yoludur; eksik veya geçersiz resim atlanır.

## Veri

```text
%USERPROFILE%\.config\aea\.zest\apps.json
%USERPROFILE%\.config\aea\.zest\history.json
%USERPROFILE%\.config\aea\.zest\zest.log
```

`apps.json` taranan uygulama dizinini saklar. `history.json` en fazla 5 son aramayı saklar. `zest.log` hotkey, hook ve kısayol ayarı hatalarını saklar.

## Autostart

zest kendisini şu anahtara kaydeder:

```text
HKCU\Software\Microsoft\Windows\CurrentVersion\Run
```

Değer adı: `zest`, komut `"<yol>\zest.exe" --background`. Yönetici hakkı gerekmez.

## Testler

```powershell
cargo test
```

## Katkı

[CONTRIBUTING.md](CONTRIBUTING.md) dosyasına bakın.

## Lisans

GPL-3.0. [LICENSE.md](LICENSE.md) dosyasına bakın.

## Depo

https://github.com/akiciemir/zest
