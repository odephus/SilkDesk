# SilkDesk v0.8 — Biyomekanik saha notları

Bu çalışma özgün Rust/Blender simülasyonu için gerçek örümcek anatomisini ve hareketini referans alır. Piksel ölçeği, davranış süresi ve malzeme katsayıları biyolojik deneyde ölçülen değerlerin birebir kopyası değildir. Uygulama gerçek hayvan videosu veya araştırma görsellerini paketlemez.

## Hareket

- Hızlı karasal örümceklerde sık görülen desen, çapraz yerleştirilmiş iki dörtlü bacak grubunun sıralı hareketidir. Fakat tüm türler veya hızlar için katı bir ritim yoktur. Yavaş yürüyüşte destek ayaklarının süresi uzar, dönüşte ayak hedefleri yer değiştirir.
- Gerçek bacaklar, eklemlerden hareket eden kitinli sert segmentlerden oluşur. Bazı eklemlerin açılması hemolenf basıncına bağlıdır; bu yüzden tüm bacağın lastik gibi uzaması doğal görünmez.
- Salticidae sıçrarken özellikle arka bacaklar itiş, ön bacaklar temas hazırlığı işlevi görür. Araştırmada sıçrarken ürettikleri ipeğin gövdenin havada eğimini ve iniş kararlılığını düzenlediği gösterilmiştir.
- SilkDesk'in ekran üzerindeki sarkaç hareketi yaratıcı bir ölçeklendirmedir; örümceğin uzayda gerçek ipek hattıyla desteklenmesi, bacak ve gövde geçişlerinin sürekliliği esas alınır.

Kaynaklar:
- [Spagna ve ark., 2011 — hızlı koşan örümceklerin yürüyüş kinematiği](https://www.americanarachnology.org/journal-joa/joa-all-volumes/detail/article/download/arac-39-01-84.pdf/)
- [Weihmann, 2013 — Cupiennius salei kinematiği ve ağırlık merkezi](https://doi.org/10.1371/journal.pone.0065788)
- [Çeşitli yüzeylerde örümcek eklem kinematiği, 2019](https://pmc.ncbi.nlm.nih.gov/articles/PMC6935789/)
- [Chen ve ark., 2013 — Salticidae'de sıçramayı stabilize eden ipek](https://doi.org/10.1098/rsif.2013.0572)
- [Chen ve ark., 2021 — sıçrama sırasında hızlı ipek üretimi](https://doi.org/10.1016/j.cub.2021.09.053)

## Doku ve görünüm

Salticidae'de renkli ve parlak bölgelerin bir bölümü yassılaşmış setaların pigmenti ve mikro yapısından oluşur. Gözler ile gövde farklı optik yüzeylerdir. Darwin'in kabuk üzerinde kamuflajı, koyu gövde ve açık renk setaların belirgin dağılımıyla ilişkilidir. Wolf modelimiz Lycosidae esintili bir yorumdur; belirli bir türün taksonomik teşhisi değildir. 

- [Townsend ve Felgenhauer, 1999 — Salticidae ve Oxyopidae pullarının mikroyapısı](https://pubmed.ncbi.nlm.nih.gov/29852725/)
- [Kuntner ve Agnarsson, 2010 — Caerostris darwini tür tanımı](https://www.americanarachnology.org/journal-joa/joa-all-volumes/detail/article/download/arac-38-02-346.pdf/)
- [Penn State Extension — Phidippus audax tanımlama](https://extension.psu.edu/bold-jumper-spider)

## Ağ ile temas

Örümcekler ipe uzanırken ön bacaklarla yoklama ve arka bacaklarla takip yapabilir. Ağdaki yerel titreşimler radyal ve spiral bağlantılarda yayılır; canlı örümcek bunları davranışına yön vermek için kullanır. Masaüstünde yerel dokunma/çekme davranışının amacı bu mekanik etkileşimi erişilebilir biçimde canlandırmaktır.

- [Örümceklerin ipek hattını kavrama davranışı — Journal of Arachnology, Smithsonian kopyası](https://stri-apps.si.edu/docs/publications/pdfs/2017_%20JoA_grasp_lines.pdf)
- [Mortimer ve ark., 2018 — ağ yapısında titreşim aktarımı](https://pmc.ncbi.nlm.nih.gov/articles/PMC5978847/)
- [Orb webde bölgesel gerilimin öğrenmeyle ayarlanması, 2013](https://pmc.ncbi.nlm.nih.gov/articles/PMC3730619/)