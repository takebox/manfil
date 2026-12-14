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
- 🧰 Integrasi dengan ripgrep, fd, fzf, zoxide, [Rclone](https://github.com/takebox/plugins/tree/main/rclone.manfil)
- 💫 Komponen input/pick/confirm/which/notify mirip Vim, auto-completion untuk cd paths.
- 🏷️ Dukungan Multi-Tab, Pilihan Lintas Direktori, Preview yang dapat Discroll (untuk video, PDF, arsip, kode, direktori, dll.)
- 🔄 Pembuatan/Penggandaan Massal, Ekstraksi Arsip, [Kompresi File](https://github.com/takebox/plugins/tree/main/compress.manfil), Mode Visual, Pemilih File, [Integrasi Git](https://github.com/takebox/plugins/tree/main/git.manfil), [Manajer Mount](https://github.com/takebox/plugins/tree/main/mount.manfil)
- 🎨 **Sistem Tema, Dukungan Mouse, [Drag and Drop](https://takebox.github.io/docs/dnd), Tong Sampah, Layout Kustom, CSI u, OSC 52, CSI 2031**
- ... dan banyak lagi!

## Status Proyek

Beta publik, dapat digunakan sebagai harian.

Manfil sedang dalam pengembangan intens, harapkan perubahan yang merusak kompatibilitas.

## Dokumentasi

- Penggunaan: https://takebox.github.io/docs/installation
- Fitur: https://takebox.github.io/features

## Diskusi

- Server Discord (utama bahasa Inggris): https://discord.gg/qfADduSdJu
- Grup Telegram (utama bahasa Mandarin): https://t.me/manfil_rs

## Pratinjau Gambar

| Platform                                                                     | Protokol                               | Dukungan                                |
| ---------------------------------------------------------------------------- | -------------------------------------- | -------------------------------------- |
| [kitty](https://github.com/kovidgoyal/kitty) (>= 0.28.0)                     | [Kitty unicode placeholders][kgp]      | ✅ Bawaan                            |
| [iTerm2](https://iterm2.com)                                                 | [Protokol gambar inline][iip]          | ✅ Bawaan                            |
| [WezTerm](https://github.com/wez/wezterm)                                    | [Protokol gambar inline][iip]          | ✅ Bawaan                            |
| [Konsole](https://invent.kde.org/utilities/konsole)                          | [Protokol kitty lama][kgp-old]          | ✅ Bawaan                            |
| [foot](https://codeberg.org/dnkl/foot)                                       | [Format grafik Sixel][sixel]         | ✅ Bawaan                            |
| [Ghostty](https://github.com/ghostty-org/ghostty)                            | [Kitty unicode placeholders][kgp]      | ✅ Bawaan                            |
| [Windows Terminal](https://github.com/microsoft/terminal) (>= v1.22.10352.0) | [Format grafik Sixel][sixel]         | ✅ Bawaan                            |
| [st-graphics](https://github.com/sergei-grechanik/st-graphics)               | [Kitty unicode placeholders][kgp]      | ✅ Bawaan                            |
| [Warp](https://www.warp.dev) (hanya macOS/Linux)                              | [Protokol gambar inline][iip]          | ✅ Bawaan                            |
| [Rex](https://www.superlogical.com/rex)                                      | [Kitty unicode placeholders][kgp]      | ✅ Bawaan                            |
| [Tabby](https://github.com/Eugeny/tabby)                                     | [Protokol gambar inline][iip]          | ✅ Bawaan                            |
| [VSCode](https://github.com/microsoft/vscode)                                | [Protokol gambar inline][iip]          | ✅ Bawaan                            |
| [Rio](https://github.com/raphamorim/rio) (>= 0.3.9)                          | [Kitty unicode placeholders][kgp]      | ✅ Bawaan                            |
| [Black Box](https://gitlab.gnome.org/raggesilver/blackbox)                   | [Format grafik Sixel][sixel]         | ✅ Bawaan                            |
| [Bobcat](https://github.com/ismail-yilmaz/Bobcat)                            | [Protokol gambar inline][iip]          | ✅ Bawaan                            |
| X11 / Wayland                                                                | Protokol sistem jendela                 | ☑️ [Überzug++][ueberzug] diperlukan      |
| Fallback                                                                     | [Seni ASCII (blok Unicode)][ascii-art] | ☑️ [Chafa][chafa] diperlukan (>= 1.16.0) |

Lihat https://takebox.github.io/docs/image-preview untuk detailnya.

<!-- Protokol -->

[kgp]: https://sw.kovidgoyal.net/kitty/graphics-protocol/#unicode-placeholders
[kgp-old]: https://github.com/takebox/manfil/blob/main/manfil-adapter/src/drivers/kgp_old.rs
[iip]: https://iterm2.com/documentation-images.html
[sixel]: https://www.vt100.net/docs/vt3xx-gp/chapter14.html
[ascii-art]: https://en.wikipedia.org/wiki/ASCII_art

<!-- Dependensi -->

[ueberzug]: https://github.com/jstkdng/ueberzugpp
[chafa]: https://hpjansson.org/chafa/

## Lisensi

Manfil berlisensi MIT. Untuk informasi lebih lanjut, lihat file [LICENSE](LICENSE).
