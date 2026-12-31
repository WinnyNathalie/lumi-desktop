# Lumi • Windows 11 x64

![Lumi](assets/lumi/f0.png)

**v5.0.1 • Rust dan Win32**

Ekstrak ZIP ke folder baru. Keluar dari Lumi lama lewat tray lalu jalankan Lumi.exe. Preferensi lama tetap digunakan. Semua gambar sudah tertanam di aplikasi.

Pilih Pratinjau → Tidur sampai diklik. Lumi tidur selama sesi ini sampai kamu klik kiri, seret atau pilih pratinjau lain. Saat bangun normal dia menatap ke depan, memiringkan kepala lalu tersenyum. Setelah berjalan dia berdiri sebentar lalu menoleh. Mode Pintar menjadwalkan jalan setiap 15–25 detik saat aman. Mode Fokus dan Kurangi gerakan tetap diutamakan.

Sebagian perjalanan Pintar punya jeda singkat di tengah rute. Lumi berdiri sejenak sebelum melanjutkan. Saat masuk tidur otomatis, Lumi memakai pose mengantuk sesaat. Pose memakai aset yang sudah ada.

Klik kanan Lumi dan pilih Mulai bersama Windows untuk membuka Lumi otomatis saat masuk ke akun Windows. Aktifkan dari folder tempat Lumi.exe akan disimpan. Kalau memindahkan EXE, pilih menu itu dua kali untuk mendaftarkan lokasi baru. Centang menunjukkan pendaftaran Lumi. Windows juga bisa mematikan aplikasi startup melalui Settings → Apps → Startup.

## Animasi 4.5

**Jatuh dan mendarat.** Angkat Lumi lalu lepas di atas taskbar. Lumi berakselerasi, memendek sebentar saat menapak, lalu memantul kecil jika cukup tinggi. Pose di udara memakai tiga gambar angkat yang sudah ada. Kurangi gerakan atau penghemat baterai melewatkan animasi jatuh.

## Patch performa 4.4

Pesan ikon tray tidak lagi diteruskan ke dirinya sendiri saat menu terbuka. Timer animasi berhenti sementara selama menu aktif. Pergerakan kursor biasa tidak lagi memicu pembaruan jendela untuk setiap pesan mouse. Saat drag posisi tetap diperbarui dan koordinat akhir diambil saat dilepas.

Keluar lewat tray sebelum membuka versi baru. Untuk membandingkan CPU, cek Task Manager dengan kursor jauh, saat menunjuk Lumi, saat menu terbuka dan sesudah menu ditutup. Opsional, jalankan .\check-cpu.ps1 dari PowerShell di paket Windows untuk pengukuran 10 detik per kondisi. Persentase memakai waktu CPU dibagi waktu nyata dan jumlah prosesor logis. Hasilnya bisa berbeda dari tampilan Task Manager. Skrip dan GUI belum diuji di Windows. Tidak ada pengukuran CPU aktual dari cloud Linux.

## Mulai

Pilih **Keluar** di tray versi lama. Ekstrak paket baru dan jalankan Lumi.exe. Pengaturan v4 tetap dipakai. Pilih **Mode → Jelajah** untuk perjalanan lebih panjang atau **Mode → Pintar** untuk selingan saat bekerja.

- Semua mode memakai batas bawah area kerja monitor sebagai lantai. Seret Lumi untuk mengubah posisi horizontal atau memindahkannya ke monitor lain. Setelah dilepas, Lumi kembali ke lantai dan mempertahankan mode. Tetap mempertahankan posisi horizontal.
- Dalam Pintar, perjalanan saat bekerja sekitar 5–8 lebar sprite. Saat tidak aktif, Lumi menjelajah lebih jauh. Taskbar berjalan 6–11 lebar sprite dan Jelajah 9–16 lebar dengan kemungkinan berlari. Tujuan menyesuaikan ruang. Lumi bisa berhenti lebih awal dekat kursor.
- Sebelum duduk, Lumi menapak sejenak. Kecuali tidur manual, Pratinjau memperagakan satu siklus animasi di tempat.

Ekstrak ZIP ke folder yang kamu pilih. Buka Lumi.exe. Tidak perlu instalasi, login atau hak admin untuk fungsi pendamping. File ini hasil cross-build GNU, belum ditandatangani dan belum diuji pada Windows asli. Windows dapat memperingatkan tentang penerbit yang belum dikenal. Verifikasi hash dengan Get-FileHash atau build sendiri dari source.

Lumi muncul dekat sudut kanan bawah dan melambai. Klik singkat untuk senyum. Seret ke posisi yang kamu mau. Klik kanan Lumi atau klik ikon di tray (mungkin di balik panah) untuk menu. Buka lagi EXE untuk memunculkan Lumi yang disembunyikan. Pilih Keluar untuk menghentikan proses. Tidak mengaktifkan startup.

- Pilih Pratinjau untuk mencoba 12 aksi. Nonaktifkan Kurangi gerakan dan hemat baterai untuk melihat semua frame. Mode Pintar sesekali berekspresi dan berjalan beberapa detik di bawah layar selama bekerja. Lumi juga merespons kursor yang mendekat. Ia menjelajah setelah 60 detik tanpa input, lalu tidur setelah lima menit tanpa input. Musik atau fokus bisa menahan pose lain.
- Pilih Monitor berdasarkan urutan dari kiri. Reset posisi kembali ke layar utama. Ukuran 48, 64, 96 DIP mengikuti skala monitor.
- Musik otomatis mengecek sesi media aktif Windows setiap dua detik. Aplikasi pemutar yang tidak melaporkan sesi atau izin yang ditolak dapat membuat Lumi tetap diam. Coba Manual. Tempo bawaan 96 BPM. Pilihan Ketuk tempo menghitung median jarak 3–6 pilihan menu, jeda di atas dua detik mereset input. Tidak mendeteksi beat audio.
- Fokus 25/45/60 menit memakai pose laptop. Buka menu lagi untuk sisa waktu dan pembatalan. Pemberitahuan selesai tanpa suara mengikuti pengaturan Windows. Pengingat minum 30/60/90 menit awalnya mati. Saat fokus, tersembunyi atau fullscreen, pengingat minum yang jatuh tempo dilewati.
- Konfigurasi ada di %LOCALAPPDATA%\Lumi\v4.txt. Untuk reset penuh, keluar lalu hapus file itu. Untuk mencopot, hapus juga EXE dan berkas paket. Tidak ada histori kegiatan.

## Build lokal

Gunakan Rust stable x64 MSVC dengan rustfmt dan clippy, Visual Studio Build Tools dengan Desktop development with C++ serta Windows SDK. Dari Developer PowerShell di root source jalankan

    .\scripts\build.ps1

Hasil berada di dist\Lumi.exe dan Lumi-Windows-x64.zip. Bila rc.exe tidak ada di PATH, ikon Explorer dapat memakai ikon generik. File .github/workflows/windows.yml akan membangun dan menyimpan artefak hanya saat dijalankan manual di GitHub. Workflow belum dijalankan. PNG dan manifest ada di assets/lumi. Build membaca urutan numerik f0 sampai f40 dan memvalidasi dimensi, RGBA serta durasi. Build mengubahnya menjadi piksel BGRA premultiplied 160×160. Ubah PNG bernama sama lalu build ulang untuk mengganti aset. Atlas dan GIF tidak dipakai runtime.

## Cek Windows

1. Keluar dari Lumi lain, tutup fullscreen, jalankan .\scripts\smoke.ps1 setelah build. Bisa juga tambahkan -Exe dengan path absolut EXE. Skrip mengecek visibilitas, gaya jendela, instans kedua dan keluar. Buka lagi EXE untuk pengujian manual.
2. Ketik di editor. Pastikan fokus tetap di editor, sudut transparan meneruskan klik dan Lumi tidak tampil di Alt-Tab. Seret melewati layar kiri pada 100/125/150%, ubah resolusi, pindahkan taskbar, lalu lepaskan monitor eksternal.
3. Coba 12 aksi, tiga drag singkat, ukuran dan mode. Periksa gerak, kedip, jeda serta posisi setelah pratinjau. Bandingkan jendela maksimal dan fullscreen pada kedua monitor. Uji sembunyikan lalu jalankan lagi dan cek tray setelah Explorer pulih.
4. Putar, jeda, ganti sesi musik. Bandingkan Manual dan Mati. Coba batalkan fokus dan selesaikan satu sesi. Coba sleep/resume saat pengingat aktif. Pastikan tidak ada tumpukan pesan. Keluar lalu cek proses sudah berakhir.
5. Untuk tiap skenario atur mode yang sesuai, catat PID Lumi dari Task Manager dan jalankan contoh berikut dengan PID aktual. Ulangi untuk idle, walking (Taskbar), music (Manual), hidden. Pengukuran 60 detik sesudah pemanasan 30 detik, termasuk jeda berjalan.

    .\scripts\measure.ps1 -ProcessId 1234 -Scenario idle

Batas yang belum diverifikasi meliputi menu saat pemilik jendela tersembunyi, perubahan DPI saat drag, aplikasi fullscreen tanpa border, Explorer restart, sinkronisasi notifikasi, penutupan worker media bila Windows macet, working set dan CPU. Adapter Win32 ada di src/win.rs. Callback monitor sinkron meminjam Vec selama enumerasi saja. Loop UI memiliki window, ikon, timer dan cache. Tiap bitmap dilepas dari DC sebelum dihapus. Worker MTA memiliki manager media, berhenti lewat kanal dengan batas tunggu UI 200 ms.
