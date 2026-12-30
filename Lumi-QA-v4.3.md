# Lumi 4.3 • Catatan pengujian

Perbaikan untuk duduk melayang dan perjalanan terlalu pendek. Versi 4.2 mengacak koordinat vertikal pada Jelajah dan Pintar saat idle. Sekarang koordinat vertikal selalu mengikuti batas bawah area kerja, kecuali ketika dipegang. Setelah dilepas, Lumi langsung kembali ke lantai. Posisi vertikal bebas pada mode Tetap tidak lagi dipertahankan. Tidak ada deteksi tepian jendela lain.

25 tes Rust lulus. Tes baru memeriksa posisi mendarat di beberapa skala dan monitor berkoordinat negatif, pembalikan arah dekat tepi, jeda berdiri 420 ms dan letak kaki pada 48/64/96/144 piksel. Seluruh 41 PNG dan manifest identik dengan v4.2. Piksel tertanam di EXE terverifikasi. Pemeriksaan format, Clippy host dan MSVC, cargo check MSVC serta build release GNU x64 lulus. Peringatan rc.exe hanya pada pemeriksaan MSVC di Linux.

Uji Windows yang masih diperlukan

1. Keluar dari versi lama lalu jalankan Lumi.exe. Pilih Mode → Jelajah. Jauhkan kursor dan amati satu perjalanan penuh tanpa Musik, Fokus, atau hemat daya.
2. Seret ke tengah layar, lalu lepas. Pastikan Lumi menapak di atas taskbar dan tetap dalam mode yang sama. Periksa saat musik, tidur dan setelah ganti monitor.
3. Periksa Pintar ketika aktif dan setelah 60 detik idle. Pada 64 DIP target aktif 256–448 DIP selama kira-kira 5–10 detik jika jalur bebas.

GUI, performa Windows dan workflow GitHub belum dijalankan dari cloud ini. EXE tidak ditandatangani.
