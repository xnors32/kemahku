CREATE TABLE pelanggan (
  id_pelanggan INT AUTO_INCREMENT PRIMARY KEY,
  no_hp VARCHAR(20) NOT NULL UNIQUE,
  nama VARCHAR(100) NOT NULL,
  alamat TEXT NOT NULL
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4;

CREATE TABLE pengguna (
  id_pengguna INT AUTO_INCREMENT PRIMARY KEY,
  username VARCHAR(50) NOT NULL UNIQUE,
  password_hash TEXT NOT NULL,
  nama VARCHAR(100) NOT NULL,
  peran VARCHAR(10) NOT NULL,
  CONSTRAINT chk_pengguna_peran CHECK (peran IN ('admin','kasir'))
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4;

CREATE TABLE kategori (
  id_kategori INT AUTO_INCREMENT PRIMARY KEY,
  nama_kategori VARCHAR(50) NOT NULL UNIQUE
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4;

CREATE TABLE merek (
  id_merek INT AUTO_INCREMENT PRIMARY KEY,
  nama_merek VARCHAR(50) NOT NULL UNIQUE
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4;

CREATE TABLE alat (
  id_alat INT AUTO_INCREMENT PRIMARY KEY,
  kode VARCHAR(20) NOT NULL UNIQUE,
  nama_alat VARCHAR(100) NOT NULL,
  id_kategori INT NOT NULL,
  id_merek INT NOT NULL,
  harga_per_hari DECIMAL(12,2) NOT NULL,
  stok_total INT NOT NULL,
  stok_tersedia INT NOT NULL,
  CONSTRAINT fk_alat_kategori FOREIGN KEY (id_kategori) REFERENCES kategori (id_kategori),
  CONSTRAINT fk_alat_merek FOREIGN KEY (id_merek) REFERENCES merek (id_merek),
  CONSTRAINT chk_alat_harga CHECK (harga_per_hari >= 0),
  CONSTRAINT chk_alat_stok_total CHECK (stok_total >= 0),
  CONSTRAINT chk_alat_stok_tersedia CHECK (stok_tersedia BETWEEN 0 AND stok_total)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4;

CREATE TABLE penyewaan (
  id_sewa INT AUTO_INCREMENT PRIMARY KEY,
  id_pelanggan INT NOT NULL,
  id_pengguna INT NOT NULL,
  tgl_sewa DATE NOT NULL DEFAULT (CURRENT_DATE),
  jatuh_tempo DATE NOT NULL,
  status VARCHAR(10) NOT NULL DEFAULT 'disewa',
  CONSTRAINT fk_sewa_pelanggan FOREIGN KEY (id_pelanggan) REFERENCES pelanggan (id_pelanggan),
  CONSTRAINT fk_sewa_pengguna FOREIGN KEY (id_pengguna) REFERENCES pengguna (id_pengguna),
  CONSTRAINT chk_sewa_status CHECK (status IN ('disewa','selesai')),
  CONSTRAINT chk_sewa_tanggal CHECK (jatuh_tempo >= tgl_sewa)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4;

CREATE TABLE detail_sewa (
  id_sewa INT NOT NULL,
  id_alat INT NOT NULL,
  jumlah INT NOT NULL,
  jumlah_kembali INT NOT NULL DEFAULT 0,
  harga_per_hari DECIMAL(12,2) NOT NULL,
  PRIMARY KEY (id_sewa, id_alat),
  CONSTRAINT fk_detail_sewa FOREIGN KEY (id_sewa) REFERENCES penyewaan (id_sewa),
  CONSTRAINT fk_detail_alat FOREIGN KEY (id_alat) REFERENCES alat (id_alat),
  CONSTRAINT chk_detail_jumlah CHECK (jumlah > 0),
  CONSTRAINT chk_detail_kembali CHECK (jumlah_kembali BETWEEN 0 AND jumlah)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4;

CREATE TABLE log_stok (
  id_log INT AUTO_INCREMENT PRIMARY KEY,
  id_alat INT NOT NULL,
  stok_lama INT NOT NULL,
  stok_baru INT NOT NULL,
  waktu TIMESTAMP NOT NULL DEFAULT CURRENT_TIMESTAMP,
  CONSTRAINT fk_log_alat FOREIGN KEY (id_alat) REFERENCES alat (id_alat)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4;
