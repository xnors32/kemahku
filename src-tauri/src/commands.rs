use crate::{hash, App};
use argon2::{Argon2, PasswordHash, PasswordVerifier};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use tauri::State;

type R<T> = Result<T, String>;
fn err(e: sqlx::Error) -> String { e.to_string() }
fn to_json<T: Serialize>(v: T) -> R<Value> { serde_json::to_value(v).map_err(|e| e.to_string()) }

#[derive(Clone, Serialize)]
pub struct Sesi { id: i32, nama: String, peran: String }

fn sesi(app: &App) -> R<Sesi> { app.sesi.lock().unwrap().clone().ok_or("Belum login".into()) }

#[derive(Serialize, sqlx::FromRow)]
struct Alat {
    id_alat: i32,
    kode: String,
    nama_alat: String,
    id_kategori: i32,
    id_merek: i32,
    harga_per_hari: f64,
    stok_total: i32,
    stok_tersedia: i32,
}

#[derive(Serialize, sqlx::FromRow)]
struct Kategori { id_kategori: i32, nama_kategori: String }

#[derive(Serialize, sqlx::FromRow)]
struct Merek { id_merek: i32, nama_merek: String }

#[derive(Serialize, sqlx::FromRow)]
struct Pelanggan { id_pelanggan: i32, no_hp: String, nama: String, alamat: String }

#[derive(Serialize, sqlx::FromRow)]
struct Pengguna { id_pengguna: i32, username: String, nama: String, peran: String }

#[derive(Serialize, sqlx::FromRow)]
struct SewaAktif {
    id_sewa: i32,
    nama: String,
    no_hp: String,
    id_alat: i32,
    nama_alat: String,
    sisa: i64,
    jatuh_tempo: String,
    terlambat: i64,
}

#[derive(Serialize, sqlx::FromRow)]
struct BiayaSewa {
    id_sewa: i32,
    tgl_sewa: String,
    jatuh_tempo: String,
    total_biaya: f64,
}

#[tauri::command]
pub async fn login(app: State<'_, App>, username: String, password: String) -> R<Sesi> {
    let row: Option<(i32, String, String, String)> = sqlx::query_as(
        "SELECT id_pengguna, nama, peran, password_hash FROM pengguna WHERE username = ?")
        .bind(username).fetch_optional(&app.db).await.map_err(err)?;
    let salah = || "Username atau password salah".to_string();
    let (id, nama, peran, h) = row.ok_or_else(salah)?;
    let h = PasswordHash::new(&h).map_err(|_| salah())?;
    Argon2::default().verify_password(password.as_bytes(), &h).map_err(|_| salah())?;
    let s = Sesi { id, nama, peran };
    *app.sesi.lock().unwrap() = Some(s.clone());
    Ok(s)
}

#[tauri::command]
pub fn logout(app: State<'_, App>) { *app.sesi.lock().unwrap() = None; }

#[tauri::command]
pub async fn daftar(app: State<'_, App>, jenis: String) -> R<Value> {
    let s = sesi(&app)?;
    let v = match jenis.as_str() {
        "alat" => {
            let rows: Vec<Alat> = sqlx::query_as(
                "SELECT id_alat, kode, nama_alat, id_kategori, id_merek, \
                 CAST(harga_per_hari AS DOUBLE) AS harga_per_hari, stok_total, stok_tersedia \
                 FROM alat ORDER BY id_alat")
                .fetch_all(&app.db).await.map_err(err)?;
            to_json(rows)?
        }
        "kategori" => {
            let rows: Vec<Kategori> = sqlx::query_as(
                "SELECT id_kategori, nama_kategori FROM kategori ORDER BY id_kategori")
                .fetch_all(&app.db).await.map_err(err)?;
            to_json(rows)?
        }
        "merek" => {
            let rows: Vec<Merek> = sqlx::query_as(
                "SELECT id_merek, nama_merek FROM merek ORDER BY id_merek")
                .fetch_all(&app.db).await.map_err(err)?;
            to_json(rows)?
        }
        "pelanggan" => {
            let rows: Vec<Pelanggan> = sqlx::query_as(
                "SELECT id_pelanggan, no_hp, nama, alamat FROM pelanggan ORDER BY nama")
                .fetch_all(&app.db).await.map_err(err)?;
            to_json(rows)?
        }
        "pengguna" if s.peran == "admin" => {
            let rows: Vec<Pengguna> = sqlx::query_as(
                "SELECT id_pengguna, username, nama, peran FROM pengguna ORDER BY id_pengguna")
                .fetch_all(&app.db).await.map_err(err)?;
            to_json(rows)?
        }
        "aktif" => {
            let rows: Vec<SewaAktif> = sqlx::query_as(
                "SELECT id_sewa, nama, no_hp, id_alat, nama_alat, sisa, \
                 DATE_FORMAT(jatuh_tempo, '%Y-%m-%d') AS jatuh_tempo, terlambat \
                 FROM v_sewa_aktif ORDER BY jatuh_tempo, id_sewa")
                .fetch_all(&app.db).await.map_err(err)?;
            to_json(rows)?
        }
        "biaya" => {
            let rows: Vec<BiayaSewa> = sqlx::query_as(
                "SELECT id_sewa, DATE_FORMAT(tgl_sewa, '%Y-%m-%d') AS tgl_sewa, \
                 DATE_FORMAT(jatuh_tempo, '%Y-%m-%d') AS jatuh_tempo, \
                 CAST(total_biaya AS DOUBLE) AS total_biaya \
                 FROM v_biaya_sewa ORDER BY id_sewa DESC")
                .fetch_all(&app.db).await.map_err(err)?;
            to_json(rows)?
        }
        _ => return Err("Akses ditolak".into()),
    };
    Ok(v)
}

/// Tambah (tanpa id) atau ubah (dengan id) master data. Khusus admin.
#[tauri::command]
pub async fn simpan(app: State<'_, App>, jenis: String, id: Option<i32>, mut data: Value) -> R<()> {
    if sesi(&app)?.peran != "admin" { return Err("Khusus admin".into()); }
    if jenis == "pengguna" {
        let p = data["password"].as_str().unwrap_or("");
        if !p.is_empty() { data["password_hash"] = hash(p)?.into(); }
        else if id.is_none() { return Err("Password wajib diisi".into()); }
    }
    let j = |f: &str| format!("JSON_UNQUOTE(JSON_EXTRACT(?, '$.{f}'))");
    let q = match (jenis.as_str(), id.is_some()) {
        ("kategori", false) => format!("INSERT INTO kategori (nama_kategori) VALUES ({})", j("nama_kategori")),
        ("kategori", true) => format!("UPDATE kategori SET nama_kategori = {} WHERE id_kategori = ?", j("nama_kategori")),
        ("merek", false) => format!("INSERT INTO merek (nama_merek) VALUES ({})", j("nama_merek")),
        ("merek", true) => format!("UPDATE merek SET nama_merek = {} WHERE id_merek = ?", j("nama_merek")),
        ("pelanggan", false) => format!(
            "INSERT INTO pelanggan (no_hp, nama, alamat) VALUES ({}, {}, {})",
            j("no_hp"), j("nama"), j("alamat")),
        ("pelanggan", true) => format!(
            "UPDATE pelanggan SET no_hp = {}, nama = {}, alamat = {} WHERE id_pelanggan = ?",
            j("no_hp"), j("nama"), j("alamat")),
        ("pengguna", false) => format!(
            "INSERT INTO pengguna (username, password_hash, nama, peran) VALUES ({}, {}, {}, {})",
            j("username"), j("password_hash"), j("nama"), j("peran")),
        ("pengguna", true) => format!(
            "UPDATE pengguna SET username = {}, password_hash = COALESCE({}, password_hash), nama = {}, peran = {} WHERE id_pengguna = ?",
            j("username"), j("password_hash"), j("nama"), j("peran")),
        ("alat", false) => format!(
            "INSERT INTO alat (kode, nama_alat, id_kategori, id_merek, harga_per_hari, stok_total, stok_tersedia) VALUES ({}, {}, CAST({} AS SIGNED), CAST({} AS SIGNED), CAST({} AS DECIMAL(12,2)), CAST({} AS SIGNED), CAST({} AS SIGNED))",
            j("kode"), j("nama_alat"), j("id_kategori"), j("id_merek"), j("harga_per_hari"), j("stok_total"), j("stok_total")),
        ("alat", true) => format!(
            "UPDATE alat SET kode = {}, nama_alat = {}, id_kategori = CAST({} AS SIGNED), id_merek = CAST({} AS SIGNED), harga_per_hari = CAST({} AS DECIMAL(12,2)), stok_tersedia = stok_tersedia + CAST({} AS SIGNED) - stok_total, stok_total = CAST({} AS SIGNED) WHERE id_alat = ?",
            j("kode"), j("nama_alat"), j("id_kategori"), j("id_merek"), j("harga_per_hari"), j("stok_total"), j("stok_total")),
        _ => return Err("Jenis tidak dikenal".into()),
    };
    let payload = data.to_string();
    let n = q.matches('?').count() - usize::from(id.is_some());
    let mut query = sqlx::query(&q);
    for _ in 0..n { query = query.bind(payload.as_str()); }
    if let Some(id) = id { query = query.bind(id); }
    query.execute(&app.db).await.map_err(err)?;
    Ok(())
}

#[derive(Serialize, Deserialize)]
pub struct Item { id_alat: i32, jumlah: i32 }

#[tauri::command(rename_all = "snake_case")]
pub async fn buat_sewa(app: State<'_, App>, id_pelanggan: i32, jatuh_tempo: String, items: Vec<Item>) -> R<i32> {
    let s = sesi(&app)?;
    let mut tx = app.db.begin().await.map_err(err)?;
    sqlx::query("CALL sp_buat_sewa(?,?,?,?)")
        .bind(id_pelanggan).bind(s.id).bind(jatuh_tempo).bind(sqlx::types::Json(&items))
        .execute(&mut *tx).await.map_err(err)?;
    let id: u64 = sqlx::query_scalar("SELECT LAST_INSERT_ID()")
        .fetch_one(&mut *tx).await.map_err(err)?;
    tx.commit().await.map_err(err)?;
    Ok(id as i32)
}

#[tauri::command(rename_all = "snake_case")]
pub async fn kembalikan(app: State<'_, App>, id_sewa: i32, id_alat: i32, jumlah: i32) -> R<()> {
    sesi(&app)?;
    sqlx::query("CALL sp_kembalikan(?,?,?)").bind(id_sewa).bind(id_alat).bind(jumlah)
        .execute(&app.db).await.map_err(err)?;
    Ok(())
}
