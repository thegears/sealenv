use std::process::Command;

use color_eyre::eyre::Result;
use rusqlite::Connection;
use zeroize::Zeroize;

use crate::{
    crypto::{self, decrypt, generate_master_key},
    db::{get_all_secrets, has_verify_key, init_db, set_secret, verify_master_key},
    get_current_project,
};

pub fn handle_setup() -> Result<()> {
    let conn = init_db()?;

    let project = get_current_project();

    let check_verify = has_verify_key(&conn, &project)?;

    if check_verify {
        println!("There is master key for this project already. Can't create different key.");
    } else {
        let mut master_key = generate_master_key();
        let mut master_key_hex = hex::encode(master_key);


        let (verify_ct, verify_nonce) = crypto::encrypt(b"OK", &master_key)?;

        master_key.zeroize();
        
        
        set_secret(&conn, &project, "__verify__", &verify_ct, &verify_nonce)?;

        println!(
            "Please save this key and don't forget it. Here is your master key: {master_key_hex}"
        );

        master_key_hex.zeroize();
    }

    Ok(())
}

fn get_master_key(conn: &Connection, project: &str) -> Result<[u8; 32]> {
    let mut master_key_hex = rpassword::prompt_password("Input the master key of project: ")?;

    let mut master_key_vec = hex::decode(master_key_hex.trim())
        .map_err(|_| color_eyre::eyre::eyre!("Wrong master key!"))?;

    master_key_hex.zeroize();
    
    let master_key: [u8; 32] = master_key_vec
        .as_slice()
        .try_into()
        .map_err(|_| color_eyre::eyre::eyre!("Wrong master key!"))?;

    master_key_vec.zeroize();

    verify_master_key(conn, project, &master_key)?;

    Ok(master_key)
}

pub fn handle_add(key: &str, value: &str) -> Result<()> {
    let conn = init_db()?;

    let project = get_current_project();

    if !has_verify_key(&conn, &project)? {
        println!("Project is not initialized. Run `sealenv setup` first.");
        return Ok(());
    }

    let mut master_key = get_master_key(&conn, &project)?;

    let (encrypted_text, nonce) = crypto::encrypt(value.as_bytes(), &master_key)?;

    master_key.zeroize();

    set_secret(&conn, &project, key, &encrypted_text, &nonce)?;

    println!("Added {key} to {project}.");

    Ok(())
}

pub fn handle_run(exec: &[String]) -> Result<()> {
    if exec.is_empty() {
        return Err(color_eyre::eyre::eyre!("No command provided."));
    }

    let conn = init_db()?;

    let project = get_current_project();

    if !has_verify_key(&conn, &project)? {
        println!("Project is not initialized. Run `sealenv setup` first.");
        return Ok(());
    }

    let mut master_key = get_master_key(&conn, &project)?;
    
    let raw_secrets = get_all_secrets(&conn, &project)?;


    let mut secrets = Vec::new();

    for (key, ciphered, nonce) in raw_secrets {
        secrets.push((key, decrypt(&ciphered, &nonce, &master_key)?));
    }

    master_key.zeroize();

    let status = Command::new(&exec[0])
        .args(&exec[1..])
        .envs(secrets)
        .status()?;

    if !status.success() {
        std::process::exit(status.code().unwrap_or(1));
    }

    Ok(())
}
