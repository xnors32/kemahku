# KemahKu
Tauri 2 + Rust (sqlx) + Svelte 5 + Tailwind 4 + Bun + MySQL 8

## Persiapan
Pastikan server MySQL 8 (atau MariaDB 10.6+) berjalan dan database sudah dibuat:

    CREATE DATABASE kemahku;

Di Arch Linux: `sudo pacman -S --needed base-devel rustup bun mariadb webkit2gtk-4.1 librsvg openssl`,
lalu `rustup default stable` dan `sudo systemctl start mariadb`.

Salin `.env.example` ke `.env`, sesuaikan user/password MySQL, contoh:

    DATABASE_URL=mysql://root:password@localhost:3306/kemahku

## Jalankan
    bun install
    bun run tauri dev

Tabel, view, trigger, procedure, dan data contoh dibuat otomatis lewat migration.
Akun awal: admin/admin123 dan kasir/kasir123.
