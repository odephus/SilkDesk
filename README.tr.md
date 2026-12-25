# SilkDesk 🕷️

Rust ile yazılan özgün, ücretsiz, MIT lisanslı Windows masaüstü örümceği. Üç türün özgün Blender 3B modelleri, eklemleri, fiziksel kılları ve doğal davranışları vardır.

## Başlat

Windows 10/11 için kaynak koddan derlemek istersen Rust stable (MSVC) gerekir.

```powershell
cd SilkDesk
cargo run --release
```

Tek başına çalıştırılabilir dosya: `target\release\silkdesk.exe`. Kurulum veya hesap gerekmez. Beta imzasızdır; dağıtılan dosyanın SHA-256 özeti ve kaynağıyla doğruluğunu kontrol edebilirsin. Taşınabilir beta: [GitHub Releases](https://github.com/odephus/SilkDesk/releases).

**Ctrl+Shift+P** ile ayarları aç; bildirim alanı simgesinden de erişebilirsin.

- Darwin kabuk örümceği köşeye özgün ağ örer. Gerçek ipek gerilimi, sarkma, titreşim, kopma ve onarım vardır.
- Wolf pusu ve kısa takip yapar; Jumper gözlemler, yaklaşır, çömelip sıçrar. Darwin ağdaki sanal avı algılar, temas sonrası sarar, merkezde beslenir.
- İmleci yavaşça yaklaştırıp hareket ettirdiğinde sanal pet tepki verir. Ani yakın hareketten ürkebilir. Oyun ve güven tepkileri yalnızca sanal örümceği etkiler.
- Bakım → yem bırak ile konumunu seç. Ağ atölyesi → **Ağa dokun** ile normal ince ipek ipleri kalın görsel parıltı olmadan tıklayıp çekebilirsin. Sağ tık veya Esc geçici etkileşim modunu iptal eder.
- Davranış günlüğü enerji, tetikte olma, alışma ve merak değerlerini, mevcut hareketi ve gerekçesini gösterir.

Örümcek normalde tıklamaları engellemez. Geçici ağ/yem seçimleri hariç ekran etkileşimini yakalamaz. Uygulama gerçek imleci hareket ettirmez, klavye/fare girdisi üretmez, ekran içeriğini kaydetmez; ağ bağlantısı, telemetri, hesap, ücretli işlev ve otomatik başlatma yoktur. Yerel bakım ve tercih bilgileri dışında veri saklanmaz.

Araştırma ve özgün model kaynakları:
- [Tür rehberi](docs/species.md)
- [Biyomekanik](docs/biomechanics.md)
- [Davranış / etoloji](docs/ethology.md)
- [Avlanma](docs/hunting.md)
- [Kıl üretimi](assets/SETAE.md)
- [Materyal kaynakları](assets/MATERIAL_REFERENCES.md)

Gerçek biyolojik türlerden ilham alınmıştır; oyun içindeki davranış ve değerler gerçek hayvanların ölçümleri değildir. Tüm avlar sanaldır.

MIT lisansı: [LICENSE](LICENSE).