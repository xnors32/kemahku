#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
mod commands;
use argon2::{password_hash::{rand_core::OsRng, SaltString}, Argon2, PasswordHasher};
use std::sync::Mutex;
use tauri::Manager;

pub struct App { pub db: sqlx::MySqlPool, pub sesi: Mutex<Option<commands::Sesi>> }

pub fn hash(p: &str) -> Result<String, String> {
    Argon2::default().hash_password(p.as_bytes(), &SaltString::generate(&mut OsRng))
        .map(|h| h.to_string()).map_err(|e| e.to_string())
}

fn main() {
    dotenvy::dotenv().ok();
    tauri::Builder::default()
        .setup(|app| {
            let db = tauri::async_runtime::block_on(async {
                let db = sqlx::MySqlPool::connect(&std::env::var("DATABASE_URL")?).await?;
                sqlx::migrate!("./migrations").run(&db).await?;
                // akun awal, hanya dibuat jika belum ada pengguna dengan peran tersebut
                for (u, p, r) in [("admin", "admin123", "admin"), ("kasir", "kasir123", "kasir")] {
                    let ada: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM pengguna WHERE peran = ?")
                        .bind(r).fetch_one(&db).await?;
                    if ada == 0 {
                        sqlx::query("INSERT INTO pengguna (username,password_hash,nama,peran) VALUES (?,?,?,?)")
                            .bind(u).bind(hash(p)?).bind(u).bind(r).execute(&db).await?;
                    }
                }
                Ok::<_, Box<dyn std::error::Error>>(db)
            })?;
            app.manage(App { db, sesi: Mutex::new(None) });
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![commands::login, commands::logout, commands::daftar, commands::simpan, commands::buat_sewa, commands::kembalikan])
        .run(tauri::generate_context!())
        .expect("gagal menjalankan aplikasi");
}
