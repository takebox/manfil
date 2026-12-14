## Manfil - ⚡️ Pengelola File Terminal yang Sangat Cepat

<img src="assets/logo.png" alt="Manfil logo" width="120" />

Manfil adalah pengelola file terminal yang ditulis dalam Rust, berdasarkan I/O asinkron non-blokir. Tujuannya adalah untuk menyediakan pengalaman manajemen file yang efisien, ramah pengguna, dan dapat disesuaikan.

- 🚀 **Dukungan Asinkron Penuh**: Semua operasi I/O bersifat asinkron, tugas CPU dibagi ke beberapa thread, memaksimalkan sumber daya yang tersedia.
- 💪 **Penjadwalan dan Manajemen Tugas Asinkron yang Canggih**: Pembaruan progres real-time, pembatalan tugas, dan penugasan prioritas internal tugas.
- 🖼️ **Dukungan Bawaan untuk Beberapa Protokol Gambar**: Juga terintegrasi dengan Überzug++ dan Chafa, mencakup hampir semua terminal.
- 🌟 **Sorotan Kode dan Dekode Gambar Bawaan**: Di kombinasikan dengan mekanisme pre-loading, sangat mempercepat pemuatan gambar dan file normal.
- 🔌 **Sistem Plugin Konkuren**: Plugin UI (menulis ulang sebagian besar UI), plugin fungsional, custom previewer/preloader/spotter/fetcher; Hanya beberapa potongan Lua.
- ☁️ **Sistem File Virtual**: Pengelolaan file jarak jauh, custom VFS provider, custom search engine.
- 📡 **Layanan Distribusi Data**: Dibangun pada arsitektur client-server (tidak diperlukan proses server tambahan), terintegrasi dengan model publish-subscribe berbasis Lua, mencapai komunikasi lintas-instance dan persistensi state.
- 📦 **Manajer Paket**: Install plugin dan tema dengan satu perintah, menjaga agar up-to-date, atau pin ke versi tertentu.
- 🧰 Integrasi dengan ripgrep, fd, fzf, zoxide, Rclone.
- 💫 Komponen input/pick/confirm/which/notify mirip Vim, pelengkapan otomatis untuk jalur cd.
- 🏷️ Dukungan Multi-Tab, Pilihan Lintas Direktori, Pratinjau yang dapat Discroll (untuk video, PDF, arsip, kode, direktori, dll.)
- 🔄 Pembuatan/Penggandaan Massal, Ekstraksi Arsip, Kompresi File, Mode Visual, Pemilih File, Integrasi Git, Manajer Mount.
- 🎨 **Sistem Tema, Dukungan Mouse, Drag and Drop, Tong Sampah, Layout Kustom, CSI u, OSC 52, CSI 2031**
- ... dan banyak lagi!

## Status Proyek

Beta publik, dapat digunakan sebagai harian.

Manfil sedang dalam pengembangan intens, harapkan perubahan yang merusak kompatibilitas.

## Lisensi

Manfil berlisensi MIT. Untuk informasi lebih lanjut, lihat file [LICENSE](LICENSE).
