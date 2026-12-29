CREATE TRIGGER trg_kurangi_stok BEFORE INSERT ON detail_sewa
FOR EACH ROW
BEGIN
  DECLARE v_stok INT;
  DECLARE v_harga DECIMAL(12,2);
  DECLARE v_msg VARCHAR(128);
  SELECT stok_tersedia, harga_per_hari INTO v_stok, v_harga
    FROM alat WHERE id_alat = NEW.id_alat FOR UPDATE;
  IF v_stok IS NULL OR v_stok < NEW.jumlah THEN
    SET v_msg = CONCAT('Stok alat ', NEW.id_alat, ' tidak cukup');
    SIGNAL SQLSTATE '45000' SET MESSAGE_TEXT = v_msg;
  END IF;
  SET NEW.harga_per_hari = v_harga;
  UPDATE alat SET stok_tersedia = stok_tersedia - NEW.jumlah
    WHERE id_alat = NEW.id_alat;
END;

CREATE TRIGGER trg_kembalikan_stok AFTER UPDATE ON detail_sewa
FOR EACH ROW
BEGIN
  IF NEW.jumlah_kembali <> OLD.jumlah_kembali THEN
    UPDATE alat
      SET stok_tersedia = stok_tersedia + NEW.jumlah_kembali - OLD.jumlah_kembali
      WHERE id_alat = NEW.id_alat;
  END IF;
END;

CREATE TRIGGER trg_log_stok AFTER UPDATE ON alat
FOR EACH ROW
BEGIN
  IF OLD.stok_tersedia <> NEW.stok_tersedia THEN
    INSERT INTO log_stok (id_alat, stok_lama, stok_baru)
      VALUES (NEW.id_alat, OLD.stok_tersedia, NEW.stok_tersedia);
  END IF;
END;
