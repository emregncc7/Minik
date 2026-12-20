<p align="right"><a href="README.md" lang="en">EN</a> &nbsp;/&nbsp; <strong>TR</strong></p>

![Minik — akşam göğünü izleyen beş piksel dost](docs/minik.svg)

<h3 align="center">Görev çubuğunun bir köşesinde beş minik dost, yedi canlı sayaç.</h3>

<p align="center">
  <a href="https://github.com/emregncc7/Minik/releases/latest/download/Minik.exe"><strong>↓ Minik.exe’yi indir</strong></a>
  &nbsp; · &nbsp; Windows 11 x64 &nbsp; · &nbsp; 21 KiB &nbsp; · &nbsp; <a href="LICENSE">MIT</a>
</p>

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="docs/dark.png">
    <img src="docs/light.png" alt="CPU, RAM, GPU, SSD ve HDD yüzdeleri ile indirme ve yükleme hızlarını gösteren görev çubuğu önizlemesi" width="720">
  </picture>
</p>

**Minik.exe’yi** çift tıkla. Gösterge birincil görev çubuğunun soluna yerleşir, Windows’un açık ve koyu temasına uyum sağlar. Kurulum ve yönetici yetkisi gerekmez. Arka plan hizmeti kurmaz, Windows ile otomatik başlamaz. Tıklamaların alttaki görev çubuğuna geçer.

> [!TIP]
> Saatin yanındaki **^** menüsünde nane yeşili kediyi bul. **Sol tıkla** göstergeyi gizleyebilir veya geri getirebilirsin. **Sağ tık → Çıkış** uygulamayı kapatır. Minik’i ikinci kez açarsan ilk kopyanın çalışmaya devam etmesi için **Hayır** seçeneğini kullan.

### Ekiple tanış

| 🐱 Kedi | 🐰 Tavşan | 🐻 Ayıcık | 🐥 Civciv | 🐸 Kurbağa | ↓ Yeşil · ↑ Mor |
| :---: | :---: | :---: | :---: | :---: | :---: |
| CPU yükü | RAM kullanımı | En yoğun GPU motoru | SSD etkinliği | HDD etkinliği | İndirme · Yükleme |

Minik soldan 16 piksel içeride **502 × 36 mantıksal piksellik** yer kaplar. Ortalanmış Başlat düzeniyle en iyi görünür. Sola hizalı simgeler veya hava durumu bileşeniyle üst üste gelebilir.

### Işıklar sönünce

![Hilalin altında uyuyan beş piksel dost](docs/goodnight.svg)

- **Masaüstünde** · Sayaçlar 2 saniyede bir güncellenir. Art arda üç sakin ölçümde aralık 4 saniyeye çıkar. Yük yükseldiğinde ilk ölçümde 2 saniyeye döner.
- **Oyunda veya tam ekran videoda** · Ön plandaki pencerenin birincil ekranı kapladığını algılayınca Minik gizlenir, sayaçları ve zamanlayıcıyı durdurur. Windows’un odak ve boyut bildirimleriyle geri gelir. Aynı pencerede tam ekrandan çıkmak da yeterlidir. Windows bildirim kaydını kabul etmezse Minik donanım sayaçlarını okumadan 4 saniyede bir pencereyi kontrol eder.
- **Kediye tıklayıp gizlediğinde** · Zamanlayıcı tamamen durur. Saatin yanındaki kedi seni bekler. Gösterge geri geldiğinde iki örnek gerektiren sayaçlarda kısa süreliğine `--` görünür.

### Bu bilgisayarda ne kadar kaynak kullandı?

**Minik 1.3.0** · Windows 11 x64 · Ryzen 5 5600, 12 mantıksal işlemci · Radeon RX 6600

| Durum | Süre | Ort. CPU | Özel çalışma kümesi | Toplam çalışma kümesi | Yazma |
| :--- | ---: | ---: | ---: | ---: | ---: |
| Masaüstü, ek test yükü yok | 64 sn | %0,0366 | 1,18 MiB | 10,83 MiB | 0 B |
| Ayrı işlemde CPU yükü | 24 sn | %0,0597 | 1,16 MiB | 10,86 MiB | 0 B |
| Kedi simgesinden gizli | 64 sn | %0,0000 | 1,16 MiB | 10,86 MiB | 0 B |
| Ön planda tam ekran pencere | 64 sn | %0,0000 | 1,16 MiB | 10,89 MiB | 0 B |
| Tam ekrandan dönüş | 16 sn | %0,0570 | 1,16 MiB | 10,89 MiB | 0 B |

64 saniyelik iki uyku testinde de Minik’in CPU zamanı ve işlemci çevrim sayacı artmadı. Tam ekran test penceresi küçüldükten yaklaşık **41 ms** sonra gösterge yeniden göründü. Bu ölçüm kontrollü bir tam ekran penceresiyle yapıldı. Oyunlardaki FPS etkisi ve hile önleme yazılımlarıyla uyumluluk test edilmedi.

<details>
<summary><strong>Ölçüm sonuçları nasıl okunur?</strong></summary>

Bu değerler tek bir testte, açılış sonrasında yaklaşık saniyede bir alınan örneklerin ortalamalarıdır. CPU tüm mantıksal işlemcilere göre hesaplandı. Özel çalışma kümesi toplam çalışma kümesine dahildir. Uyku sırasında da RAM’in bir bölümü kullanımda kalır. Sıfır, ölçülen aralıkta artış gözlenmediğini gösterir. Sonuçlar sürücüye, iş yüküne ve masaüstüne göre değişebilir.

Yazma değerleri Minik’in işlem G/Ç sayaçlarından gelir. Windows ve diğer uygulamalar diske yazmaya devam edebilir. Minik aygıt sayaçlarını sorgular. Ölçüm geçmişi tutmaz, dosya içeriği okumaz veya bir sunucuya bağlanmaz. Kendin ölçmek için Minik çalışırken 64 bit PowerShell’de `.\tools\measure.ps1 -Seconds 64` komutunu çalıştırabilirsin.

</details>

<details>
<summary><strong>Sayaçların anlamı ve sakin çalışma eşikleri</strong></summary>

- Sakin bir ölçümde CPU ve okunabilen GPU kullanımı en fazla %15, okunabilen her diskin etkinliği en fazla %10 ve toplam ağ trafiği en fazla 256.000 B/sn olmalıdır. RAM’in dolu olması tek başına güncellemeyi hızlandırmaz. Windows zamanlayıcıyı 250 ms’ye kadar erteleyebilir.
- CPU için `GetSystemTimes`, RAM için fiziksel bellek doluluğu kullanılır. GPU değeri okunabilen kartlar arasındaki en yoğun motora aittir. [D3DKMTQueryStatistics](https://learn.microsoft.com/en-us/windows-hardware/drivers/ddi/d3dkmthk/nf-d3dkmthk-d3dkmtquerystatistics) desteği sürücüye göre değişebilir.
- Disk yüzdeleri ilk algılanan SSD ve HDD’nin meşgul olduğu süreyi gösterir. Ağ hızları etkin fiziksel bağdaştırıcılardaki yerel ağ aktarımlarını da içerir. Hız birimleri ondalık KB/sn ve MB/sn’dir. Okunamayan sayaçlarda `--` görünür.

</details>

### Kaynaktan derleme

Rust x64 MSVC araç zinciri, Visual Studio C++ derleme araçları ve Windows SDK gerekir. Minik doğrudan Win32 çağrıları yapar ve dış crate kullanmaz.

```powershell
$env:RUSTFLAGS = '-C target-feature=+crt-static'
cargo test --offline
cargo build --release --offline
```

Çıktı `target\release\Minik.exe` dosyasıdır. Dokuz canlı Windows kontrolü için gösterge görünürken `cargo test --offline -- --ignored --test-threads=1` komutunu çalıştır. Kontrollerden biri göstergeyi kısa süreliğine görev çubuğunun arkasına alır.

<p align="center">✦ &nbsp; <a href="https://github.com/emregncc7/Minik/releases">Sürümler</a> &nbsp; · &nbsp; <a href="LICENSE">MIT lisansı</a> &nbsp; · &nbsp; <a href="README.md">English</a> &nbsp; ✦</p>
