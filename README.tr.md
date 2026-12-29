<p align="center"><picture><img src=".github/assets/icon.png" width="84" alt="ControllerToMouse imleç simgesi"></picture></p>

<h1 align="center">ControllerToMouse</h1>

<p align="center">Xbox, PlayStation veya USB oyun kolunu Windows faresine çevirir; tetiklerle hızı anlık ayarlar.</p>

<p align="center">
  <a href="#kurulum">Kurulum</a> |
  <a href="#varsayilan-tuslar">Tuşlar</a> |
  <a href="docs/translations.md">Çeviriler</a> |
  <a href="README.md">English</a>
</p>

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset=".github/assets/hero-tr-dark.png">
    <img src=".github/assets/hero-tr-light.png" width="840" alt="ControllerToMouse ayar penceresi: açık fare modu, ölü bölge çizgili canlı hız göstergesi ve hız ön ayarları">
  </picture>
</p>

## Neden ve durum

Bilgisayarı koltuktan ya da masadan uzakta kontrolcüyle yönetmek için genelde Steam'i açık tutmak veya ağır kontrolcü yazılımları kurmak gerekir. ControllerToMouse, Steam, arka plan servisi ve yönetici onayı gerektirmeden sistem tepsisinde çalışan tek bir 6,4 MB Windows uygulamasıdır.

Durum: Beta (`v0.1.0`), Windows üzerinde günlük masaüstü kullanımına hazır.

## Özellikler

- Sol çubukla dairesel ölü bölge, üstel yanıt eğrisi ve piksel altı küsurat biriktirme kullanarak imleci titreme olmadan hareket ettirir.
- Tetiklere basma derinliğine göre hızı kademesiz ayarlar: `LT` / `L2` hem imleci hem sayfa kaydırmayı %28'e kadar yavaşlatır, `RT` / `R2` imleci 2,35 kata kadar hızlandırır.
- Sağ çubukla dikey ve yatay kaydırma yapar; istenirse doğal kaydırma yönüne geçilebilir.
- Yüz tuşlarını, omuz tuşlarını ve yön tuşlarını fare tıklamalarına, tarayıcı geri/ileri tuşlarına, `Enter`, `Esc` ve basılı tutunca tekrar eden ok tuşlarına bağlar.
- `L3 + R3` ile her an açılıp kapanır; XInput kontrolcülerde açılırken tek, duraklatılırken iki kısa titreşim verir.
- Sen duraklatmadıkça masaüstünde de tam ekran pencerelerde de çalışmaya devam eder.
- Duraklatma, kablo çıkması veya çıkış anında basılı kalmış tüm fare ve klavye tuşlarını otomatik serbest bırakır.
- Sistem tepsisinden açılan koyu tema ayar panelinde canlı çubuk ve tetik göstergeleri, anlık kayıt ve 15 dil arasında canlı dil değiştirme sunar.

## Başlamadan önce

- Yalnızca Windows desteklenir. XInput, Windows Raw Input ve `SendInput` üzerine kurulu olduğu için Linux ve macOS'ta çalışmaz.
- Varsayılan olarak yönetici yetkisi istemez ve UAC onayı çıkarmadan sessizce başlar. Windows güvenlik sınırı (UIPI) nedeniyle Görev Yöneticisi veya kurulum pencereleri gibi yönetici yetkili pencerelere tıklaması için Yönetici olarak çalıştırman gerekir.
- Xbox 360 uyumlu XInput kontrolcü ile canlı doğrulandı. PlayStation (DualSense / DualShock 4), Nintendo Switch Pro ve genel USB HID kolları Windows Raw Input (`RIDEV_INPUTSINK`) ile arka planda titreşimsiz okunur; farklı donanımlarla test geri bildirimleri değerlidir.
- `ControllerToMouse.exe` yanında `config.toml` varsa taşınabilir modda onu kullanır; yoksa `%APPDATA%\ControllerToMouse\config.toml` konumunda otomatik oluşturur.

## Kurulum

Windows 10 veya 11 ile [Rust](https://www.rust-lang.org/tools/install) 1.92 ve üzeri gerekir (Rust 1.94.1 ile denendi).

```powershell
cargo build --release
.\target\release\ControllerToMouse.exe
```

Ayar penceresi yeşil **Açık** göstergesiyle açıldığında sol çubuğu hareket ettirerek imleci hemen deneyebilirsin. Pencereyi `X` ile kapattığında uygulama kapanmaz, sistem tepsisine gizlenir; simgeye tıklayınca yeniden açılır.

Sistem tepsisinde sessiz başlatmak için (Windows ile başlat seçeneği de bunu kullanır):

```powershell
.\target\release\ControllerToMouse.exe --minimized
```

Pencereyi açmadan bağlı kontrolcüleri ve anlık girişleri kontrol etmek için:

```powershell
.\target\release\ControllerToMouse.exe --probe
```

Birim testlerini çalıştırmak için:

```powershell
cargo test
```

<a name="varsayilan-tuslar"></a>

## Varsayılan tuşlar

| Kontrol | Varsayılan işlev | Not |
| --- | --- | --- |
| Sol çubuk | İmleç hareketi | Dairesel ölü bölge `%14`, eğri `2.1` |
| Sağ çubuk | Dikey ve yatay kaydırma | Ölü bölge `%18`, eğri `1.8` |
| `LT` / `L2` | Hassas yavaş mod | İmleci ve kaydırmayı kademesiz yavaşlatır |
| `RT` / `R2` | Hızlı mod | İmleci kademesiz hızlandırır |
| `A` / `B` / `X` | Sol / Sağ / Orta tık | `A` basılı tutulunca sürükle-bırak çalışır |
| `Y` / `Back` | `Enter` / `Esc` | Panelden veya `config.toml` üzerinden değişebilir |
| `LB` / `RB` | Tarayıcı geri / ileri | `XBUTTON1` / `XBUTTON2` gönderir |
| Yön tuşları | Ok tuşları | Basılı tutulunca `340 ms` sonra tekrar eder |
| `L3 + R3` | Fare modunu aç / kapat | İstediğin an titreşim geri bildirimiyle aç/kapa |

## Çeviriler

Uygulama varsayılan olarak İngilizce başlar; Bulgarca ([`locales/bg.toml`](locales/bg.toml)), Çekçe ([`locales/cs.toml`](locales/cs.toml)), Almanca ([`locales/de.toml`](locales/de.toml)), Yunanca ([`locales/el.toml`](locales/el.toml)), İspanyolca ([`locales/es.toml`](locales/es.toml)), Fransızca ([`locales/fr.toml`](locales/fr.toml)), Macarca ([`locales/hu.toml`](locales/hu.toml)), Litvanca ([`locales/lt.toml`](locales/lt.toml)), Felemenkçe ([`locales/nl.toml`](locales/nl.toml)), Lehçe ([`locales/pl.toml`](locales/pl.toml)), Portekizce ([`locales/pt.toml`](locales/pt.toml)), İsveççe ([`locales/sv.toml`](locales/sv.toml)), Türkçe ([`locales/tr.toml`](locales/tr.toml)) ve Ukraynaca ([`locales/uk.toml`](locales/uk.toml)) yerleşik olarak gelir. Ana ekrandaki Sistem bölümünden dili anında değiştirebilirsin.

Başka bir dil eklemek için [`docs/translations.md`](docs/translations.md) dosyasına bakabilirsin.

## Lisans

[MIT Lisansı](LICENSE) ile yayımlanmıştır.
