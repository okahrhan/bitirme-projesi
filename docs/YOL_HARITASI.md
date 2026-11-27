# Bitirme Projesi Yol Haritası

**Kriptografi Laboratuvarı + Uçtan Uca Şifreli Mesajlaşma**
Rust · WebAssembly · Leptos · Axum · PostgreSQL (Docker) · Arch Linux

> **Claude için:** Bu dosya projenin tek plan kaynağıdır. İlk işaretlenmemiş (`- [ ]`) adımdan başla.
> Bir adım, "Bitti sayılır" ölçütlerinin hepsi sağlanınca biter; o zaman kutuyu `- [x]` yap ve commit at.
> `CLAUDE.md`'deki çalışma kurallarına uy: matematik fonksiyonlarını önce Oğuzhan yazar.
>
> **Oğuzhan için:** Her oturumda Claude'a sadece şunu demen yeterli:
> *"YOL_HARITASI.md'ye bak, kaldığımız yerden devam edelim."*

## İçindekiler

| Aşama | Konu | Süre (günde 4–5 saat) |
|---|---|---|
| 0 | Hazırlık | yarım gün |
| 1 | Geliştirme ortamı (Arch + Docker + Rust + Leptos) | 1. gün |
| 2 | Çekirdek matematik I: modüler aritmetik | 1.–2. gün |
| 3 | Çekirdek matematik II: asallık, RSA, ÇKT, Diffie–Hellman | 3.–4. gün |
| 4 | Laboratuvar arayüzü (Leptos + WASM) | 5.–7. gün |
| 5 | Sunucu ve veritabanı | 8.–9. gün |
| 6 | Uçtan uca şifreli mesajlaşma | 10.–12. gün |
| 7 | Test, yayına alma, demo | 13.–14. gün |
| 8 | Eklemeler (isteğe bağlı) | 3.–4. hafta |
| 9 | Tez yazımı (kodla paralel başlar) | 2–3 hafta |

## Bir mesajın yolculuğu (projenin özü)

1. **Ayşe'nin tarayıcısı (WASM):** rastgele 256 bitlik K üretilir; mesaj K ile AES-GCM'le şifrelenir.
2. **Ayşe'nin tarayıcısı:** K, Mehmet'in RSA açık anahtarıyla şifrelenir (bir kopyası da Ayşe'nin kendi anahtarıyla).
3. **Sunucu:** şifreli metin + şifreli anahtarlar + nonce veritabanına yazılır. Sunucu ne K'yı ne mesajı görür.
4. **Mehmet'in tarayıcısı:** kendi gizli anahtarıyla K'yı, K ile mesajı çözer.

---

## Aşama 0 — Hazırlık

- [ ] **Adım 0.1 — Danışman onayı** *(Oğuzhan'ın kararıyla şimdilik atlandı, 2026-11-27)*
  - **Ne:** Danışmana mail gönderildi mi, onay geldi mi kontrol et. Teslim tarihi, tez uzunluğu, biçim kuralları öğrenilmeli.
  - **Neden:** Plan teslim tarihine göre sıkıştırılacak ya da genişletilecek.
  - **Bitti sayılır:** Onay ve teslim tarihi `docs/gunluk.md`'ye yazıldı. (Onay henüz gelmediyse bu adımı not düşüp Aşama 1'e geçmek serbest.)

- [x] **Adım 0.2 — Belgeler klasörü**
  - **Ne:** `docs/gunluk.md` ve `docs/tez_notlari.md` dosyalarını oluştur. Günlüğe her gün sonunda 3 satır: *bugün ne yaptım / nerede takıldım / yarın ne yapacağım*.
  - **Bitti sayılır:** İki dosya var, günlüğün ilk girdisi yazıldı.

---

## Aşama 1 — Geliştirme Ortamı (1. gün)

- [x] **Adım 1.1 — Temel paketler (Arch)**
  - **Ne:**
    ```bash
    sudo pacman -Syu
    sudo pacman -S --needed base-devel git rustup docker docker-compose openssl pkgconf
    rustup default stable
    rustup target add wasm32-unknown-unknown
    ```
  - **Neden:** `wasm32-unknown-unknown` hedefi, Rust'ın tarayıcı için WebAssembly üretebilmesini sağlar. `base-devel`, bazı crate'lerin derlenmesi için gereken C araçlarını kurar.
  - **Bitti sayılır:** `rustc --version` çalışıyor; `rustup target list --installed` çıktısında `wasm32-unknown-unknown` var.
  - **Not:** Rust daha önce `pacman -S rust` ile kurulduysa `rustup` ile çakışır; önce `sudo pacman -R rust`.

- [x] **Adım 1.2 — Docker**
  - **Ne:**
    ```bash
    sudo systemctl enable --now docker
    sudo usermod -aG docker $USER     # sonra oturumu kapatıp aç (ya da: newgrp docker)
    docker run --rm hello-world
    ```
  - **Neden:** PostgreSQL'i Docker'da çalıştıracağız; Arch'ın PostgreSQL paketi ana sürüm yükseltmelerinde veriyi elle taşımayı (`pg_upgrade`) gerektirir.
  - **Bitti sayılır:** `hello-world` kapsayıcısı (container) `sudo` olmadan çalışıyor.

- [x] **Adım 1.3 — PostgreSQL kapsayıcısı**
  - **Ne:**
    ```bash
    docker run -d --name bitirme-db --restart unless-stopped \
      -e POSTGRES_USER=oguzhan \
      -e POSTGRES_PASSWORD=gelistirme_parolasi \
      -e POSTGRES_DB=bitirme \
      -p 5432:5432 \
      -v bitirme-veri:/var/lib/postgresql/data \
      postgres:17
    docker exec -it bitirme-db psql -U oguzhan -d bitirme -c "SELECT version();"
    ```
  - **Neden:** `-v bitirme-veri:...` adlandırılmış birim (volume): kapsayıcı silinse de veri kalır. `--restart unless-stopped`: bilgisayar açılınca veritabanı da açılır.
  - **Bitti sayılır:** `SELECT version();` bir PostgreSQL sürümü döndürüyor.
  - **Anlama sorusu:** Kapsayıcı ile görüntü (image) arasındaki fark ne?

- [x] **Adım 1.4 — Rust araçları**
  - **Ne:**
    ```bash
    cargo install cargo-leptos --locked
    cargo install cargo-generate
    cargo install sqlx-cli --no-default-features --features rustls,postgres
    ```
  - **Neden:** `cargo-leptos` istemciyi WASM'a, sunucuyu yerel koda derleyip ikisini birlikte çalıştırır. `sqlx-cli` veritabanı göçlerini (migration) yönetir.
  - **Bitti sayılır:** `cargo leptos --version` ve `sqlx --version` çalışıyor.
  - **Not:** Bu kurulumlar uzun sürebilir (10–20 dk); normal.

- [x] **Adım 1.5 — Proje iskeleti**
  - **Ne:**
    1. Leptos'un Axum şablonunu geçici bir klasöre oluştur: `cargo leptos new --git https://github.com/leptos-rs/start-axum` (proje adı: `bitirme`, geçici bir dizinde).
    2. Oluşan dosyaları bu klasörün (CLAUDE.md'nin bulunduğu) köküne taşı; `CLAUDE.md` ve `docs/` korunmalı.
    3. `cargo new --lib cekirdek`
    4. Kök `Cargo.toml`'a ekle: `[workspace] members = ["cekirdek"]` (kök paket kendiliğinden üyedir) ve bağımlılıklara `cekirdek = { path = "cekirdek" }`.
    5. `.env` dosyası: `DATABASE_URL=postgres://oguzhan:gelistirme_parolasi@localhost:5432/bitirme`
  - **Neden:** Matematik (`cekirdek`) ile web uygulaması baştan ayrı dursun.
  - **Bitti sayılır:** `cargo leptos watch` çalışıyor, tarayıcıda (genelde `http://127.0.0.1:3000`) şablonun sayaç sayfası açılıyor.
  - **Claude için:** Şablonun ürettiği `Cargo.toml`'daki `ssr` / `hydrate` özelliklerini (features) Oğuzhan'a açıkla: hangi kod nerede derleniyor?

- [x] **Adım 1.6 — Git**
  - **Ne:** `git init`, `.gitignore`'a `target/`, `.env`, `node_modules/` ekle; ilk commit. GitHub'da **özel** depo aç ve gönder.
  - **Bitti sayılır:** İlk commit GitHub'da görünüyor; `.env` depoda **yok**.

---

## Aşama 2 — Çekirdek Matematik I: Modüler Aritmetik (1.–2. gün)

> Bu aşamadan itibaren her fonksiyonun **bir teoremi ve bir testi** olacak. Kodu önce Oğuzhan yazar.

- [ ] **Adım 2.1 — Bağımlılıklar**
  - **Ne:** `cekirdek/Cargo.toml`:
    ```toml
    [dependencies]
    num-bigint = { version = "0.4", features = ["rand"] }
    num-traits = "0.2"
    num-integer = "0.1"
    rand = "0.8"
    getrandom = { version = "0.2", features = ["js"] }
    ```
  - **Neden:** `num-bigint` büyük tamsayıları saklar ve temel işlemleri yapar; algoritmaları biz yazarız. `getrandom`'ın `js` özelliği, WASM'da tarayıcının güvenli rastgele sayı üretecini (`crypto.getRandomValues`) kullanmasını sağlar. Bu sürüm kombinasyonu birbiriyle uyumludur (num-bigint 0.4 → rand 0.8 → getrandom 0.2).
  - **Bitti sayılır:** Hem `cargo build -p cekirdek` hem `cargo build -p cekirdek --target wasm32-unknown-unknown` hatasız.
  - **Claude için:** Sürümleri yükseltmek istersen uyumu docs.rs'ten doğrula; getrandom 0.3'te WASM ayarı farklıdır.

- [ ] **Adım 2.2 — Hızlı modüler üs alma**
  - **Ne:** `pub fn us_al_mod(taban: &BigUint, us: &BigUint, modul: &BigUint) -> BigUint` — kare-al-çarp (square-and-multiply). Hazır `modpow`'u kullanma; testte karşılaştırma için kullan.
    ```
    sonuc = 1; taban = taban mod m
    while us > 0:
        if us tek: sonuc = sonuc * taban mod m
        taban = taban * taban mod m
        us = us / 2
    ```
  - **Neden:** RSA ve Diffie–Hellman'ın hepsi buna dayanır. Üs e için yalnızca O(log e) çarpma gerekir (2048 bitlik üs ≈ 2048 kare + en fazla 2048 çarpma).
  - **Elle örnek:** 13 = (1101)₂. 3¹ ≡ 3, 3² ≡ 2, 3⁴ ≡ 4, 3⁸ ≡ 2 (mod 7). 3¹³ ≡ 2·4·3 = 24 ≡ 3 (mod 7). Sağlama: 3⁶ ≡ 1 ⇒ 3¹³ ≡ 3.
  - **Bitti sayılır:** `3^13 mod 7 = 3` testi; rastgele 100 üçlü için `modpow` ile eşitlik testi; `m = 1` kenar durumu testi geçiyor.

- [ ] **Adım 2.3 — Genişletilmiş Öklid**
  - **Ne:** `pub fn genisletilmis_oklid(a: &BigInt, b: &BigInt) -> (BigInt, BigInt, BigInt)` → `(ebob, x, y)`, `a·x + b·y = ebob`. Katsayılar negatif olabilir, o yüzden `BigInt` (işaretli).
  - **Neden:** RSA'da gizli üs d bununla bulunur. Tezde Bézout özdeşliğinin yapıcı ispatı.
  - **Elle örnek:** 240 = 5·46 + 10, 46 = 4·10 + 6, 10 = 1·6 + 4, 6 = 1·4 + 2, 4 = 2·2 ⇒ ebob = 2 = 47·46 − 9·240.
  - **Bitti sayılır:** Örnek testi + rastgele çiftlerde `a·x + b·y == ebob` ve `ebob`'un `num-integer`'ın `gcd`'siyle eşitliği.

- [ ] **Adım 2.4 — Modüler ters**
  - **Ne:** `pub fn mod_ters(a: &BigUint, n: &BigUint) -> Option<BigUint>` — ebob ≠ 1 ise `None`; değilse x'i [0, n) aralığına taşı.
  - **Neden:** Ters ancak ve ancak ebob(a, n) = 1 ise vardır; bunu tipte (`Option`) göstermek matematiği dürüstçe ifade eder.
  - **Bitti sayılır:** `17⁻¹ mod 3120 = 2753` (17·2753 = 46801 = 15·3120 + 1); `mod_ters(6, 9) == None`; rastgele testlerde `a·ters ≡ 1`.

- [ ] **Adım 2.5 — Tez notu**
  - **Ne:** `docs/tez_notlari.md`'ye: modüler aritmetiğin tanımı, denklik sınıfları, Bézout özdeşliği ve ispatı, kare-al-çarp yönteminin karmaşıklığı.
  - **Bitti sayılır:** Her konu için en az yarım sayfa taslak.

---

## Aşama 3 — Çekirdek Matematik II (3.–4. gün)

- [ ] **Adım 3.1 — Fermat testi (bilerek kusurlu)**
  - **Ne:** `pub fn fermat_testi(n: &BigUint, taban: &BigUint) -> bool` — aⁿ⁻¹ ≢ 1 (mod n) ise kesin bileşik.
  - **Neden:** 561 = 3·11·17 bir Carmichael sayısıdır: aralarında asal her taban için Fermat testini geçer. Laboratuvarda "neden Fermat yetmez?" bununla gösterilecek.
  - **Bitti sayılır:** `fermat_testi(561, 2) == true` (yanlış "asal" cevabı) bir testle belgelendi.

- [ ] **Adım 3.2 — Miller–Rabin**
  - **Ne:** `pub fn miller_rabin(n: &BigUint, tur: u32) -> bool` ve adım gösterimi için `miller_rabin_tek_taban(n, a) -> bool`.
    n − 1 = 2ˢ·d (d tek) yaz. x = aᵈ mod n; x = 1 ya da x = n − 1 ise tur geçer. Değilse en fazla s − 1 kez kare al; n − 1 çıkarsa tur geçer, çıkmazsa n bileşik. Küçük n'leri (n < 4, çift sayılar) ayrıca ele al.
  - **Neden:** Bileşik n için tabanların en fazla 1/4'ü yanıltıcıdır (Rabin), k turda hata ≤ 4⁻ᵏ; 40 turda < 2⁻⁸⁰.
  - **Elle örnek (n = 561, a = 2):** 560 = 2⁴·35. 2³⁵ ≡ 263; 263² ≡ 166; 166² ≡ 67; 67² ≡ 1 (mod 561). Dizi n − 1'e uğramadan 1'e ulaştı: 67, 1'in aşikâr olmayan karekökü (67 ≢ ±1). Asal modülde ℤ/pℤ bir cisim olduğundan x² ≡ 1 ⇒ x ≡ ±1; demek ki 561 bileşik.
  - **Bitti sayılır:** `miller_rabin_tek_taban(561, 2) == false`; ilk 10.000 sayıda deneme bölmesiyle tam uyum; 561, 1105, 1729 için `false`.

- [ ] **Adım 3.3 — Rastgele asal üretimi**
  - **Ne:** `pub fn rastgele_asal(bit: u64) -> BigUint`: rastgele sayı üret, en üst biti ve en alt biti 1 yap; ilk ~100 asala bölünebilirlikle ele; sonra Miller–Rabin (40 tur); bulana kadar tekrarla.
  - **Neden:** Asal sayı teoremi: N civarında asal olma olasılığı ≈ 1/ln N. 1024 bitte ln N ≈ 710; yalnız tek sayılarla ortalama ≈ 355 deneme. Bu hesap teze girecek.
  - **Bitti sayılır:** 512 ve 1024 bitlik asal üretiliyor; tam bit uzunluğu testi geçiyor; ortalama deneme sayısı ve süre ölçülüp günlüğe yazıldı.

- [ ] **Adım 3.4 — RSA anahtar üretimi**
  - **Ne:** `AcikAnahtar { n, e }` ve `GizliAnahtar { n, d, p, q, dp, dq, qters }` yapıları; `pub fn rsa_anahtar_uret(bit: u64) -> (AcikAnahtar, GizliAnahtar)`.
    p ≠ q asal; n = pq; φ(n) = (p−1)(q−1); e = 65537 (ebob(e, φ) ≠ 1 ise yeni asal); d = e⁻¹ mod φ(n); dp = d mod (p−1); dq = d mod (q−1); qters = q⁻¹ mod p.
    Ayrıca adım gösterimi için p, q, e'yi dışarıdan alan `rsa_anahtar_kur(p, q, e)` fonksiyonu.
  - **Oyuncak örnek:** p = 61, q = 53 → n = 3233, φ = 3120; e = 17 → d = 2753; dp = 53, dq = 49, qters = 38.
  - **Bitti sayılır:** Oyuncak örneğin tüm değerleri testte birebir; 2048 bit üretim çalışıyor.

- [ ] **Adım 3.5 — RSA şifreleme / çözme**
  - **Ne:** `sifrele(m, &acik) = mᵉ mod n`, `coz(c, &gizli) = cᵈ mod n`; m < n değilse hata (`Result`).
  - **Neden (tez):** ed ≡ 1 (mod φ(n)) ve Euler teoremi ⇒ m^{ed} ≡ m (mod n); ebob(m, n) ≠ 1 durumu ÇKT ile ayrı ispatlanır.
  - **Bitti sayılır:** `65^17 mod 3233 = 2790` ve `2790^2753 mod 3233 = 65`; rastgele 2048 bitlik anahtarlarla `coz(sifrele(m)) == m`.

- [ ] **Adım 3.6 — ÇKT ile hızlı çözme**
  - **Ne:** `coz_ckt(c, &gizli)`: m₁ = c^{dp} mod p, m₂ = c^{dq} mod q, h = qters·(m₁ − m₂) mod p (çıkarmada negatife düşmemeye dikkat!), m = m₂ + h·q (Garner).
  - **Neden:** Yarı uzunlukta iki üs alma ≈ 4 kat hızlı. Ölçülüp teze grafik olarak girecek.
  - **Bitti sayılır:** Rastgele testlerde `coz_ckt == coz`; 2048 bitte süre farkı ölçüldü (`--release` ile!).

- [ ] **Adım 3.7 — Diffie–Hellman**
  - **Ne:** Ortak parametreler (p, g); `dh_gizli_uret`, `dh_acik_hesapla(g, a, p) = gᵃ mod p`, `dh_ortak_sir(B, a, p) = Bᵃ mod p`. Gerçek boyut için RFC 3526'daki 2048 bitlik MODP grubu (Grup 14) sabiti.
  - **Neden:** Açık kanaldan ortak sır kurmak; güvenlik ayrık logaritma probleminin zorluğuna dayanır.
  - **Oyuncak örnek:** p = 23, g = 5, a = 6, b = 15 ⇒ A = 8, B = 19, ortak sır = 2.
  - **Bitti sayılır:** Oyuncak örnek testi; rastgele gizlilerle iki tarafın aynı sırrı bulduğu test.

- [ ] **Adım 3.8 — Çekirdek gözden geçirme**
  - **Ne:** `cargo test -p cekirdek`, `cargo clippy`, her `pub` öğeye `///` belge yorumu; ortak kod incelemesi. `cekirdek`'in WASM'a derlendiğini tekrar doğrula.
  - **Bitti sayılır:** Tüm testler yeşil, clippy uyarısı yok, belge yorumları tamam.
  - **Tez notu:** Fermat/Euler teoremleri, Carmichael sayıları, Miller–Rabin'in doğruluğu ve hata sınırı, RSA doğruluk ispatı, ÇKT, Diffie–Hellman → `docs/tez_notlari.md`.

> ⚠️ **Sınırlılık (teze yazılacak):** Dolgusuz "ders kitabı RSA'sı" gerçek hayatta güvensizdir (deterministik, çarpımsal yapı). Biz RSA'yı yalnızca rastgele K'yı taşımak için kullanıyoruz; OAEP eklemesi Aşama 8'de. Kodumuz zamanlama gibi yan kanal saldırılarına karşı korunmuyor.

---

## Aşama 4 — Laboratuvar Arayüzü: Leptos + WASM (5.–7. gün)

- [ ] **Adım 4.1 — Leptos temelleri**
  - **Ne:** Şablondaki sayacı incele: `#[component]`, `signal`, `view!`. Kendi bileşenin: iki sayı gir → `cekirdek`'teki fonksiyonla ebob göster.
  - **Neden:** İnce taneli reaktiflik: veri değişince yalnızca ona bağlı DOM parçası güncellenir.
  - **Bitti sayılır:** ebob kutusu çalışıyor; matematik tarayıcıda WASM içinde çalışıyor.

- [ ] **Adım 4.2 — Düzen ve yönlendirme**
  - **Ne:** Üst menü: Ana sayfa · Modüler Aritmetik · Asallık · RSA · Diffie–Hellman · Mesajlar (`leptos_router`).
  - **Bitti sayılır:** Tüm sayfalara menüden geçiliyor.

- [ ] **Adım 4.3 — Modüler aritmetik sayfası**
  - **Ne:** a, e, n gir → kare-al-çarp adım tablosu (bit, kare, ara sonuç). Genişletilmiş Öklid için bölme ve geri yerine koyma tablosu. Bunun için `cekirdek`'e adım listesi döndüren ikiz fonksiyonlar ekle (`us_al_mod_adimli` vb.) ve test et.
  - **Bitti sayılır:** 3¹³ mod 7 ve (240, 46) örnekleri yol haritasındaki elle hesapla aynı tabloyu veriyor.

- [ ] **Adım 4.4 — Asallık sayfası**
  - **Ne:** Sayı gir → Fermat ve Miller–Rabin yan yana; 561 için Fermat yanılıyor, Miller–Rabin tanık gösteriyor. "Rastgele N bitlik asal üret" düğmesi + süre.
  - **Bitti sayılır:** 561, 1105, 1729 doğru davranıyor.

- [ ] **Adım 4.5 — RSA sayfası**
  - **Ne:** Oyuncak mod (p, q, e girilir, tüm ara değerler görünür) ve gerçek mod (2048 bit). Mesaj → şifrele → çöz. ÇKT'li/ÇKT'siz süre karşılaştırma düğmesi.
  - **Bitti sayılır:** p = 61, q = 53, e = 17, m = 65 → c = 2790 → 65 ekranda.

- [ ] **Adım 4.6 — Diffie–Hellman sayfası**
  - **Ne:** Solda Ayşe, sağda Mehmet, ortada "herkesin gördüğü kanal". Gizliler yalnızca kendi tarafında; sonunda iki tarafta aynı sır.
  - **Bitti sayılır:** Oyuncak örnekte iki tarafta 2.

- [ ] **Adım 4.7 — Arayüz donmasın**
  - **Ne:** 2048 bit anahtar üretimi tarayıcıyı saniyelerce dondurabilir. Önce "hesaplanıyor…" göstergesi (hesaptan önce arayüzün çizilmesine fırsat ver); yetmezse Web Worker'a taşımayı değerlendir.
  - **Bitti sayılır:** Üretim sırasında kullanıcı bir gösterge görüyor.

---

## Aşama 5 — Sunucu ve Veritabanı (8.–9. gün)

- [ ] **Adım 5.1 — Sunucu bağımlılıkları**
  - **Ne:** Kök `Cargo.toml`'a `sqlx` (`runtime-tokio`, `postgres`, `macros`, `chrono` ya da `time`), `argon2`, `dotenvy` ekle — hepsi `optional = true` ve `ssr` özelliğine bağlı.
  - **Neden:** Bunlar WASM'a derlenemez; yalnızca sunucu derlemesine girmeli.
  - **Bitti sayılır:** `cargo leptos build` hem istemciyi hem sunucuyu hatasız derliyor.

- [ ] **Adım 5.2 — Şema (göç)**
  - **Ne:** `sqlx migrate add ilk_sema`, dosyaya:
    ```sql
    CREATE TABLE kullanicilar (
        id             BIGSERIAL PRIMARY KEY,
        kullanici_adi  TEXT UNIQUE NOT NULL,
        parola_ozeti   TEXT NOT NULL,          -- Argon2 özeti, parolanın kendisi DEĞİL
        rsa_n          TEXT NOT NULL,          -- açık anahtar (onaltılık)
        rsa_e          TEXT NOT NULL,
        olusturma      TIMESTAMPTZ NOT NULL DEFAULT now()
    );

    CREATE TABLE oturumlar (
        belirtec       TEXT PRIMARY KEY,       -- rastgele 32 bayt, onaltılık
        kullanici_id   BIGINT NOT NULL REFERENCES kullanicilar(id) ON DELETE CASCADE,
        son_gecerlilik TIMESTAMPTZ NOT NULL
    );

    CREATE TABLE mesajlar (
        id                     BIGSERIAL PRIMARY KEY,
        gonderen_id            BIGINT NOT NULL REFERENCES kullanicilar(id),
        alici_id               BIGINT NOT NULL REFERENCES kullanicilar(id),
        sifreli_metin          BYTEA NOT NULL,   -- AES-GCM çıktısı
        nonce                  BYTEA NOT NULL,
        alici_icin_anahtar     TEXT NOT NULL,    -- K, alıcının RSA anahtarıyla şifreli
        gonderen_icin_anahtar  TEXT NOT NULL,    -- K, gönderenin RSA anahtarıyla şifreli
        gonderim               TIMESTAMPTZ NOT NULL DEFAULT now()
    );
    CREATE INDEX ON mesajlar (alici_id, gonderim);
    CREATE INDEX ON mesajlar (gonderen_id, gonderim);
    ```
    `sqlx migrate run` ile uygula.
  - **Neden (tez):** Şema sunucunun bilgi sınırını gösterir: düz metin ve gizli anahtar sütunu yok. Ama üst veri (kim, kime, ne zaman) var — bunu da dürüstçe yazacağız.
  - **Bitti sayılır:** `docker exec -it bitirme-db psql -U oguzhan -d bitirme -c '\dt'` üç tabloyu gösteriyor.
  - **SQL alıştırması:** Oğuzhan, `psql`'de elle bir kullanıcı ekleyip `SELECT` ile görsün, sonra silsin.

- [ ] **Adım 5.3 — Bağlantı havuzu**
  - **Ne:** Sunucu açılışında `.env`'den `DATABASE_URL` oku, `PgPool` kur, Leptos bağlamına (context) / Axum durumuna koy; açılışta göçleri çalıştır (`sqlx::migrate!()`).
  - **Neden:** Her istekte yeni bağlantı açmak yavaş; havuz bağlantıları yeniden kullanır.
  - **Bitti sayılır:** Sunucu açılışta bağlanıyor; veritabanı kapalıyken anlaşılır bir hata veriyor.

- [ ] **Adım 5.4 — Kayıt olma**
  - **Ne:** Sunucu fonksiyonu `kayit_ol(ad, parola, rsa_n, rsa_e)`: parolayı Argon2 ile özetle, ekle. İstemci: önce tarayıcıda RSA anahtarı üret, açık anahtarı gönder, gizli anahtarı localStorage'a koy.
  - **Bitti sayılır:** Yeni kullanıcı tabloda; `parola_ozeti` `$argon2` ile başlıyor; aynı adla ikinci kayıt anlaşılır hata veriyor.

- [ ] **Adım 5.5 — Giriş, çıkış, oturum**
  - **Ne:** `giris_yap(ad, parola)`: özeti doğrula, rastgele belirteç üret, `oturumlar`'a yaz, `HttpOnly` + `SameSite=Lax` çerez olarak gönder. `cikis_yap`: satırı sil, çerezi temizle. Yardımcı: `mevcut_kullanici()` çerezden kullanıcıyı bulur (süresi geçmişse yok sayar).
  - **Bitti sayılır:** Yanlış parola reddediliyor; giriş sonrası sayfa yenilenince oturum duruyor; çıkış çalışıyor.

- [ ] **Adım 5.6 — Açık anahtar getirme**
  - **Ne:** `acik_anahtar_getir(kullanici_adi) -> (n, e)`; yalnızca giriş yapmış kullanıcılar çağırabilsin.
  - **Bitti sayılır:** Başka kullanıcının n, e değerleri geliyor.

---

## Aşama 6 — Uçtan Uca Şifreli Mesajlaşma (10.–12. gün)

- [ ] **Adım 6.1 — Simetrik katman**
  - **Ne:** `cekirdek`'e `aes-gcm` ekle; `simetrik_sifrele(K: &[u8; 32], metin: &[u8]) -> (nonce, sifreli)` ve `simetrik_coz`. Nonce 12 bayt, her mesajda yeni (getrandom).
  - **Neden:** RSA uzun mesajlar için uygun değil (m < n) ve yavaş; hibritte ağır işi AES yapar. GCM ayrıca bütünlük sağlar.
  - **Bitti sayılır:** `coz(sifrele(x)) == x`; şifreli metnin tek baytı değişince çözme hata veriyor; WASM'a derleniyor.

- [ ] **Adım 6.2 — Hibrit paket**
  - **Ne:** `mesaj_paketle(metin, alici_acik, gonderen_acik) -> MesajPaketi` ve `mesaj_ac(&paket, &gizli, alici_mi: bool) -> Result<String, _>`. K'yı tamsayıya çevirip RSA ile şifrele (onaltılık metin olarak sakla).
  - **Bitti sayılır:** Alıcı açabiliyor, gönderen açabiliyor, üçüncü kişinin anahtarı açamıyor (test).

- [ ] **Adım 6.3 — Mesaj gönderme**
  - **Ne:** İstemci: alıcı adı + metin → açık anahtarı çek → paketi tarayıcıda oluştur → `mesaj_gonder(paket)`. Sunucu gönderen olarak **yalnızca oturumdaki kullanıcıyı** yazar (istemciden gelen gönderen bilgisine güvenme).
  - **Bitti sayılır:** `mesajlar`'a satır düşüyor; `sifreli_metin` okunamaz baytlar.

- [ ] **Adım 6.4 — Mesajları okuma**
  - **Ne:** `mesajlarimi_getir()`: oturumdaki kullanıcının gönderdiği/aldığı mesajlar (JOIN ile kullanıcı adlarıyla). İstemci her birini kendi gizli anahtarıyla açıp sohbet görünümünde göstersin.
  - **Bitti sayılır:** İki tarayıcıda (biri gizli pencere) iki kullanıcı karşılıklı mesajlaşabiliyor.

- [ ] **Adım 6.5 — "Sunucu ne görüyor?" paneli**
  - **Ne:** Her mesajın yanında düğme: veritabanındaki ham kayıt ile düz metin yan yana.
  - **Neden:** Jüriye "sunucu okuyamıyor" iddiasının canlı kanıtı; demonun doruk noktası.
  - **Bitti sayılır:** Panel çalışıyor.

- [ ] **Adım 6.6 — Sınırlılıklar**
  - **Ne:** `docs/tez_notlari.md`'ye: gizli anahtar localStorage'da (tarayıcı verisi silinirse kayıp), başka cihazdan eski mesajlar okunamaz, üst veri sunucuda görünür, açık anahtarın doğruluğu doğrulanmıyor (sunucu sahte anahtar verebilir — ortadaki adam).
  - **Bitti sayılır:** Liste yazıldı.

---

## Aşama 7 — Test, Yayına Alma, Demo (13.–14. gün)

- [ ] **Adım 7.1 — Uçtan uca senaryo**
  - **Ne:** İki kayıt → giriş → mesajlaşma → çıkış → yeniden giriş. Hataları listele, tek tek düzelt.
  - **Bitti sayılır:** Senaryo hatasız.

- [ ] **Adım 7.2 — Performans ölçümleri**
  - **Ne:** 1024 ve 2048 bit: anahtar üretim süresi (10 deneme ort.), ortalama asal deneme sayısı, ÇKT'li/ÇKT'siz çözme süresi. Hem yerel (`--release`) hem tarayıcıda (WASM). Sonuçları tabloya dök.
  - **Neden (tez):** Teorik tahminlerle (≈355 deneme, ≈4 kat) karşılaştırma.
  - **Bitti sayılır:** `docs/olcumler.md` tablosu hazır.

- [ ] **Adım 7.3 — Yayına alma**
  - **Ne:** Bir VPS'te Docker Compose ile (uygulama + PostgreSQL), önünde HTTPS (ör. Caddy). `cargo leptos build --release`.
  - **Neden:** Jüri bağlantıya tıklayıp denesin. Tarayıcının kripto API'leri güvenli bağlamda (HTTPS) çalışır.
  - **Bitti sayılır:** Site HTTPS adresinden açılıyor, tüm akış çalışıyor.

- [ ] **Adım 7.4 — Demo provası**
  - **Ne:** 5 dakikalık akış: (1) 561'de Fermat'ın yanılması, (2) oyuncak RSA, (3) iki kullanıcıyla mesajlaşma, (4) "Sunucu ne görüyor?" paneli. En az iki prova.
  - **Bitti sayılır:** Prova < 5 dakika.

---

## Aşama 8 — Eklemeler (isteğe bağlı, 3.–4. hafta)

- [ ] **Adım 8.1 — Gizli anahtarı parolayla sarmalama:** Paroladan Argon2 (tuzlu) ile anahtar türet, gizli RSA anahtarını AES-GCM ile şifrele, sunucuda sakla; girişte tarayıcı indirip açsın. *Bitti:* başka tarayıcıdan eski mesajlar okunuyor.
- [ ] **Adım 8.2 — OAEP dolgusu:** RSA şifrelemeye OAEP (RFC 8017). *Bitti:* OAEP testleri geçiyor; tezde "neden dolgu?" bölümü.
- [ ] **Adım 8.3 — Sonlu cisim üzerinde eliptik eğriler:** y² = x³ + ax + b (mod p); nokta toplama, çift-ve-topla skaler çarpım; küçük p için noktaları ızgarada çizen sayfa; ECDH. *Bitti:* grup aksiyomları rastgele noktalarla test ediliyor; ECDH iki tarafta aynı sır.
- [ ] **Adım 8.4 — Arayüz cilası:** renkler, mobil uyum, Türkçe hata mesajları.

---

## Aşama 9 — Tez Yazımı (kodla paralel)

- [ ] **Adım 9.1 — Biçim:** Danışmanın şablonu/kuralları (LaTeX ya da Word) netleşti.
- [ ] **Adım 9.2 — Bölümler:** `docs/tez_notlari.md`'den genişletilerek:
  1. Giriş — kriptografinin kısa tarihi, açık anahtar devrimi, amaç
  2. Matematiksel ön bilgiler — bölünebilirlik, Bézout, modüler aritmetik, (ℤ/nℤ)ˣ, Fermat, Euler, ÇKT (ispatlarıyla)
  3. Asallık testleri — deneme bölmesi, Fermat, Carmichael, Miller–Rabin ve hata sınırı, asal üretim maliyeti
  4. RSA — üretim, doğruluk ispatı, güvenlik, ÇKT hızlandırması, dolgusuz RSA'nın zayıflıkları
  5. Diffie–Hellman — protokol, ayrık logaritma, ortadaki adam
  6. Uçtan uca mimari — hibrit şifreleme, sunucunun bilgi sınırı, şema
  7. Uygulama — Rust/WASM gerekçesi, crate yapısı, test yaklaşımı
  8. Deneysel sonuçlar — ölçüm tabloları, teoriyle karşılaştırma
  9. Sonuç ve sınırlılıklar
- [ ] **Adım 9.3 — Kaynakça:** Hoffstein–Pipher–Silverman, *An Introduction to Mathematical Cryptography*; Menezes–van Oorschot–Vanstone, *Handbook of Applied Cryptography*; Rivest–Shamir–Adleman (1978); Diffie–Hellman (1976); RFC 3526; RFC 8017.
- [ ] **Adım 9.4 — Danışmana taslak, düzeltmeler, teslim.**

---

## Takvim özeti

| Gün | Adımlar | Gün sonu hedefi |
|---|---|---|
| 0 | 0.1–0.2 | Danışman, günlük |
| 1 | 1.1–1.6 | Ortam kurulu, iskelet çalışıyor, ilk commit |
| 2 | 2.1–2.5 | Modüler aritmetik + testler + tez notu |
| 3 | 3.1–3.3 | Fermat, Miller–Rabin, asal üretimi |
| 4 | 3.4–3.8 | RSA, ÇKT, DH; çekirdek tamam |
| 5 | 4.1–4.3 | Leptos temelleri, menü, modüler aritmetik sayfası |
| 6 | 4.4–4.5 | Asallık ve RSA sayfaları |
| 7 | 4.6–4.7 | DH sayfası, gösterge |
| 8 | 5.1–5.3 | Bağımlılıklar, şema, havuz |
| 9 | 5.4–5.6 | Kayıt, giriş, açık anahtar |
| 10 | 6.1–6.2 | Simetrik + hibrit |
| 11 | 6.3–6.4 | Gönderme ve okuma |
| 12 | 6.5–6.6 | Panel, sınırlılıklar |
| 13 | 7.1–7.2 | Hatalar, ölçümler |
| 14 | 7.3–7.4 | Yayın, demo provası |
| 3.–4. hafta | 8.x | Eklemeler |
| paralel + 2–3 hafta | 9.x | Tez |
