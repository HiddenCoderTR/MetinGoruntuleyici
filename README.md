# Metin Görüntüleyici (Salt Okunur)

Rust ile geliştirilmiş, grafik arayüzlü (GUI), basit, hızlı ve **salt okunur (read-only)** bir metin/dosya görüntüleyici uygulaması.

## Özellikler

- **Salt Okunur (Read-Only) Görüntüleme:** Dosya üzerinde hiçbir düzenleme, yazma veya kaydetme işlemi yapılmaz; yalnızca güvenli görüntüleme ve metin kopyalama sunar.
- **Karakter Kodlaması (Decoder) Seçimi:**
  - `UTF-8`
  - `UTF-8 (BOM)`
  - `UTF-16 LE`
  - `UTF-16 BE`
  - `Windows-1254`
  - `ISO-8859-9`
  - `Windows-1252`
  - `ASCII`
  - Seçilen decoder değiştirildiğinde açık dosya anında yeni kodlamayla yeniden çözümlenir.
  - Bozuk veya geçersiz bayt dizilerinde uygulama çökmez; lossy decoding (`U+FFFD` replacement character) ile güvenli şekilde görüntülenir.
- **Canlı Dosya Takibi (Live Reload):**
  - Açık olan dosya disk üzerinde güncellendiğinde (örneğin başka bir editör tarafından kaydedildiğinde veya log dosyasına yeni satır eklendiğinde) arayüz otomatik olarak güncellenir.
  - Dosyanın üst dizini izlendiği için, atomik kaydetme (geçici dosya oluşturup yeniden adlandırma / silip yeniden oluşturma) yapan editörlerde de dosya takibi kopmadan çalışmaya devam eder.
- **Basit ve Temiz Arayüz:**
  - Üst barda yalnızca **Dosya Aç** butonu, **Decoder** açılır listesi ve açık dosya adı/yolu bulunur.
  - Komut satırı argümanı ile (`metin-goruntuleyici <dosya_yolu>`) veya sürükle-bırak yöntemiyle dosya açılabilir.

## Kurulum ve Çalıştırma

### Gereksinimler

- [Rust ve Cargo](https://www.rust-lang.org/tools/install) (Edition 2021+)

### Geliştirme Modunda Çalıştırma

```bash
cargo run
```

Belirli bir dosyayı doğrudan açmak için:

```bash
cargo run -- /yol/dosya.txt
```

### Release Derleme

```bash
cargo build --release
```

Derlenen çalıştırılabilir dosya `target/release/metin-goruntuleyici` (Windows'ta `target\release\metin-goruntuleyici.exe`) konumunda oluşturulur.

### Testleri Çalıştırma

```bash
cargo test
```

## Lisans

Bu proje **GNU General Public License v3.0 (GPL-3.0)** ile lisanslanmıştır. Ayrıntılar için [LICENSE](LICENSE) dosyasına bakın.
