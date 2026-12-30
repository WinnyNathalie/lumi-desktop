# Lumi • panduan visual 4.1

Satu penguin biru pastel matte. Pertahankan wajah hati krem, pipi peach, mata navy dengan satu titik cahaya, paruh kuning jingga dan syal butter-yellow. Ambil contoh warna dari f0. Gunakan bintang kuning pada headset, laptop dan botol. Hindari kilap plastik, ungu, mulut manusia, bayangan lantai dan detail baru yang mengganggu pada 48 DIP.

Sumber visual adalah Lumi-Dot-Concept.png yang disetujui. Pose dibuat dengan imagegen, diseleksi per baris dari beberapa lembar, dipisahkan berdasarkan alpha dan diskalakan seragam tanpa stretch. Beberapa detail lokal disusun dari bagian pose lain. Aset lama tidak dicampur.

## Kontrak

Baca assets/lumi/manifest.json. Setiap frame adalah pasangan nama file tanpa ekstensi dan milidetik. Atlas QA 1920 × 2240 terdiri dari 6 kolom × 7 baris, urutan numerik f0 sampai f40, sel terakhir kosong. Sel RGBA 320 × 320, anchor virtual (160,312). Tepi bawah saat menapak sekitar y=309 dengan selisih beberapa piksel untuk antialias. Saat terangkat, pertahankan anchor, jangan ratakan kaki kembali. Untuk arah kiri, cerminkan sprite gerak setelah menentukan sampel piksel. Jadwalkan f2 sebagai miring kepala terpisah. Frame f36–f40 adalah napas, jeda mengetik, menelan dan dua fase kunyah.

Baca QA dari atas ke bawah dalam urutan tabel di laporan. Setengah kiri berlatar terang dan kanan gelap. Tiga pose utama per klip. QA-48/60/72 untuk 48 DIP pada 100/125/150%, QA-64/80/96 untuk 64 DIP, QA-96/120/144 untuk 96 DIP. GIF menampilkan 12 klip dalam 4 kolom × 3 baris dari kiri ke kanan. Durasi demonstrasi 6 detik pada interval 50 ms, lalu seluruh demonstrasi mengulang. Pose sekali putar kembali ke idle dalam GIF. Ketepatan waktu mengikuti manifest, bukan pembulatan GIF. Jangan gunakan GIF atau atlas QA dalam aplikasi.

## Perbandingan v4 dan v4.1

Loop-walking.gif, Loop-typing.gif dan Loop-music.gif menampilkan versi lama di atas dan revisi di bawah, masing-masing 48 dan 64 piksel pada latar terang dan gelap. Durasi tiap siklus sama dengan manifest. GIF musik membulatkan batas frame ke 10 ms terdekat sehingga satu transisi dapat bergeser 5 ms. Aplikasi menggunakan milidetik asli.

Gunakan sudut tiga perempat untuk menampilkan kedua kaki. Pertahankan laptop tepat di tengah dan gerakkan sirip di belakang layar. Saat musik, jaga garis headset dan gunakan perubahan ekspresi untuk mendukung anggukan.
