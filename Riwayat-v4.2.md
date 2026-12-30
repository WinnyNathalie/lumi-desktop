# Lumi v4.2 • Perilaku Pintar dan Musik

## Cara mencoba di Windows 11 x64

1. Pilih Keluar di tray Lumi lama. Jangan hapus %LOCALAPPDATA%\Lumi\v4.txt. Simpan EXE lama sebagai cadangan. Ekstrak ZIP baru ke folder terpisah lalu buka Lumi.exe baru. Bisa juga mengganti EXE sesudah versi lama berhenti. Untuk kembali, keluar lalu jalankan versi lama.
2. Pilih Mode → Pintar. Pilihan lama, termasuk Tetap atau Jelajah, sengaja dipertahankan. Untuk tes, pilih Musik → Mati, pastikan Fokus, Kurangi gerakan dan hemat daya tidak aktif. Jauhkan kursor dari Lumi dan lanjutkan bekerja selama sekitar satu menit.
3. Amati ekspresi dan jalan pendek. Dekatkan kursor setelah sebelumnya jauh untuk melihat kepala miring 0,8 detik lalu wajah kembali menghadap depan selama 0,65 detik. Tidak perlu klik. Ada jeda 30 detik sebelum reaksi berikutnya dan kursor perlu menjauh dulu. Perpindahan sangat cepat bisa luput di antara pembaruan.
4. Pilih Musik → Manual selama 15–20 detik untuk melihat seluruh rangkaian. Pratinjau hanya satu siklus pendek. Kembalikan ke Otomatis bila diinginkan. Saat fokus, laptop tetap lebih diutamakan daripada musik.
5. Coba fullscreen, berpindah monitor dengan drag, hemat daya, sembunyikan/tampilkan, dan sleep/resume. Untuk tampilan lebih tenang gunakan Mode → Tetap atau Kurangi gerakan.

## Interaksi tambahan

- Klik singkat saat bebas memicu senyum, kepala miring atau lambaian. Lambaian klik dibatasi agar tidak berulang cepat. Ketika fokus, pratinjau, reaksi lain atau penghematan gerak aktif, klik ini dilewati.
- Dalam Pintar, setelah minimal dua menit tanpa input, saat kembali Lumi menyapa sekali bila bebas. Sapaan dilewati jika kondisi tidak memungkinkan. Tidak ada antrean.
- Saat fokus, setelah 4–6 rangkaian ketikan ada kedipan dan jeda tambahan 1,4–2,1 detik dengan wajah ke depan. Laptop tetap terlihat. Arah mata tidak dilacak.
- Sesekali bila jalan pendek berakhir dekat tepi samping, Lumi memiringkan kepala sekitar 1,15 detik lalu berjalan balik bila jalur aman. Jeda minimal 150 detik antarpercobaan. Seluruh tubuh tetap terlihat dan bisa diseret. Lumi tidak bersembunyi di luar layar atau langsung berpindah ke sisi lain.

## Perbedaan terhadap v4.1

- Pintar saat bekerja menjadwalkan senyum, kepala miring atau lambaian singkat sekitar setiap 8–18 detik, dengan kedip dan napas yang sudah ada. Lambaian spontan berjeda minimal 90 detik. Aksi tidak dipaksakan ketika sedang sibuk.
- Jalan pendek sekitar setiap 25–45 detik di tepi bawah area kerja, sejauh 55–105% ukuran sprite. Tujuan ada di monitor yang sama. Bila kursor memasuki jalur, jalan dibatalkan. Angka waktu adalah sasaran. Jeda bisa lebih panjang karena interupsi, keselamatan, jarak antargerakan atau jadwal timer. Saat benar-benar idle, eksplorasi mulai 60 detik dan tidur mulai 5 menit seperti sebelumnya.
- Saat kursor mendekat, Lumi memakai pose penasaran dan menghadap depan. Tidak ada pelacakan mata, webcam, pembacaan isi layar atau pencatatan tombol. Tidak ada riwayat koordinat baru.
- Musik memakai tiga pose headphone lama dengan senyum, pejam mata, anggukan, goyangan kecil bagian atas badan dan jeda. Bagian kaki tetap. Tidak ada gerak sirip baru atau analisis audio. Tempo simulasi 96 BPM atau Ketuk tempo. Hemat daya dan Kurangi gerakan memakai pose statis.
- Tidak menambah timer, jaringan atau layanan. Konfigurasi, mode lain, dan semua aset tetap kompatibel dengan v4.1. Dokumen visual v4.1 di source menjelaskan asal aset.

## Bukti dan batas uji

21 tes Rust lulus di Linux, termasuk jadwal deterministik satu jam simulasi, batas idle, prioritas, perlindungan kursor, cooldown, interupsi, arah, tempo, alpha dan kestabilan kaki. cargo fmt --check, cargo test --locked, Clippy host dan Windows MSVC serta cargo check MSVC lulus. rc.exe tidak tersedia saat pemeriksaan MSVC di Linux. Build release GNU x64 dengan MinGW menghasilkan PE32+ GUI berikon. Seluruh 41 PNG dan manifest 12 klip identik byte demi byte dengan arsip v4.1. Blok 41 frame hasil build terverifikasi di EXE.

GUI v4.2 belum dijalankan di Windows asli. Tray, DPI, penanganan fullscreen, media, perilaku visual aktual, RAM dan CPU perlu diuji di Windows. EXE belum ditandatangani. Skrip PowerShell dan CI tidak dijalankan di cloud ini.

SHA-256 Lumi.exe
6be7444ff45c123031cb40d2616950d8cc036cd33caec52b00824b27f86d9ed2  Lumi.exe
