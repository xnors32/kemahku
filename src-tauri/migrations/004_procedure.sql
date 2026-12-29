CREATE PROCEDURE sp_buat_sewa(
  IN p_pelanggan INT, IN p_pengguna INT, IN p_jatuh_tempo DATE, IN p_items JSON)
BEGIN
  DECLARE v_id INT;
  IF p_items IS NULL OR JSON_LENGTH(p_items) = 0 THEN
    SIGNAL SQLSTATE '45000' SET MESSAGE_TEXT = 'Daftar alat kosong';
  END IF;

  INSERT INTO penyewaan (id_pelanggan, id_pengguna, jatuh_tempo)
  VALUES (p_pelanggan, p_pengguna, p_jatuh_tempo);
  SET v_id = LAST_INSERT_ID();

  INSERT INTO detail_sewa (id_sewa, id_alat, jumlah)
  SELECT v_id, jt.id_alat, jt.jumlah
  FROM JSON_TABLE(p_items, '$[*]' COLUMNS (
    id_alat INT PATH '$.id_alat',
    jumlah INT PATH '$.jumlah'
  )) AS jt
  ORDER BY jt.id_alat;
END;

CREATE PROCEDURE sp_kembalikan(IN p_id INT, IN p_alat INT, IN p_jumlah INT)
BEGIN
  DECLARE v_id INT;
  IF p_jumlah IS NULL OR p_jumlah <= 0 THEN
    SIGNAL SQLSTATE '45000' SET MESSAGE_TEXT = 'Jumlah harus lebih dari 0';
  END IF;

  SELECT id_sewa INTO v_id FROM penyewaan WHERE id_sewa = p_id FOR UPDATE;

  UPDATE detail_sewa SET jumlah_kembali = jumlah_kembali + p_jumlah
    WHERE id_sewa = p_id AND id_alat = p_alat;
  IF ROW_COUNT() = 0 THEN
    SIGNAL SQLSTATE '45000' SET MESSAGE_TEXT = 'Alat tidak ada pada sewa ini';
  END IF;

  UPDATE penyewaan SET status = 'selesai'
  WHERE id_sewa = p_id AND NOT EXISTS (
    SELECT 1 FROM detail_sewa
    WHERE id_sewa = p_id AND jumlah_kembali < jumlah);
END;
