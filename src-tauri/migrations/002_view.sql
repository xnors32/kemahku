CREATE VIEW v_sewa_aktif AS
SELECT s.id_sewa, p.nama, p.no_hp, a.id_alat, a.nama_alat,
       d.jumlah - d.jumlah_kembali AS sisa,
       s.jatuh_tempo, (s.jatuh_tempo < CURRENT_DATE) AS terlambat
FROM penyewaan s
JOIN pelanggan p USING (id_pelanggan)
JOIN detail_sewa d USING (id_sewa)
JOIN alat a USING (id_alat)
WHERE d.jumlah_kembali < d.jumlah;

CREATE VIEW v_biaya_sewa AS
SELECT s.id_sewa, s.tgl_sewa, s.jatuh_tempo,
       SUM(d.jumlah * d.harga_per_hari) * GREATEST(DATEDIFF(s.jatuh_tempo, s.tgl_sewa), 1) AS total_biaya
FROM penyewaan s
JOIN detail_sewa d USING (id_sewa)
GROUP BY s.id_sewa, s.tgl_sewa, s.jatuh_tempo;
