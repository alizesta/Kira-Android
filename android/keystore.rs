//! Android credential vault: AES-256-GCM with a non-exportable key held by Android Keystore.
//! Only ciphertext is written, in the app-private data directory.
use jni::objects::{JByteArray, JObject, JValue};
use jni::{JNIEnv, JavaVM};
use kira_app::credentials::{CredentialTarget, CredentialVault, CredentialVaultError as E};
use kira_core::credentials::{SecretBytes, SecretLease};
use std::path::PathBuf;

const ALIAS: &str = "kira.vault.v1";

pub struct KeystoreVault {
    vm: JavaVM,
    directory: PathBuf,
}

impl KeystoreVault {
    pub fn new(vm: JavaVM, directory: PathBuf) -> Self {
        Self { vm, directory }
    }

    fn path(&self, target: &CredentialTarget) -> PathBuf {
        self.directory.join(target.as_str().replace(':', "_"))
    }

    fn crypt(&self, target: &CredentialTarget, iv: Option<&[u8]>, data: &[u8]) -> Result<(Vec<u8>, Vec<u8>), E> {
        let mut env = self.vm.attach_current_thread().map_err(|_| E::Unavailable)?;
        let result = env.with_local_frame(32, |env| cipher(env, target.as_str().as_bytes(), iv, data));
        if result.is_err() {
            let _ = env.exception_clear();
        }
        result.map_err(|_| if iv.is_some() { E::Unreadable } else { E::Unavailable })
    }
}

fn key<'a>(env: &mut JNIEnv<'a>) -> jni::errors::Result<JObject<'a>> {
    let provider = env.new_string("AndroidKeyStore")?;
    let store = env
        .call_static_method("java/security/KeyStore", "getInstance", "(Ljava/lang/String;)Ljava/security/KeyStore;", &[JValue::Object(&provider)])?
        .l()?;
    env.call_method(&store, "load", "(Ljava/security/KeyStore$LoadStoreParameter;)V", &[JValue::Object(&JObject::null())])?;
    let alias = env.new_string(ALIAS)?;
    let existing = env
        .call_method(&store, "getKey", "(Ljava/lang/String;[C)Ljava/security/Key;", &[JValue::Object(&alias), JValue::Object(&JObject::null())])?
        .l()?;
    if !existing.is_null() {
        return Ok(existing);
    }
    let aes = env.new_string("AES")?;
    let generator = env
        .call_static_method("javax/crypto/KeyGenerator", "getInstance", "(Ljava/lang/String;Ljava/lang/String;)Ljavax/crypto/KeyGenerator;", &[JValue::Object(&aes), JValue::Object(&provider)])?
        .l()?;
    // PURPOSE_ENCRYPT | PURPOSE_DECRYPT
    let builder = env.new_object("android/security/keystore/KeyGenParameterSpec$Builder", "(Ljava/lang/String;I)V", &[JValue::Object(&alias), JValue::Int(3)])?;
    for (method, value) in [("setBlockModes", "GCM"), ("setEncryptionPaddings", "NoPadding")] {
        let text = env.new_string(value)?;
        let array = env.new_object_array(1, "java/lang/String", &text)?;
        env.call_method(&builder, method, "([Ljava/lang/String;)Landroid/security/keystore/KeyGenParameterSpec$Builder;", &[JValue::Object(&array)])?;
    }
    let spec = env.call_method(&builder, "build", "()Landroid/security/keystore/KeyGenParameterSpec;", &[])?.l()?;
    env.call_method(&generator, "init", "(Ljava/security/spec/AlgorithmParameterSpec;)V", &[JValue::Object(&spec)])?;
    env.call_method(&generator, "generateKey", "()Ljavax/crypto/SecretKey;", &[])?.l()
}

/// Encrypts when `iv` is `None`, otherwise decrypts. Returns (iv, output).
fn cipher(env: &mut JNIEnv<'_>, aad: &[u8], iv: Option<&[u8]>, data: &[u8]) -> jni::errors::Result<(Vec<u8>, Vec<u8>)> {
    let key = key(env)?;
    let name = env.new_string("AES/GCM/NoPadding")?;
    let cipher = env
        .call_static_method("javax/crypto/Cipher", "getInstance", "(Ljava/lang/String;)Ljavax/crypto/Cipher;", &[JValue::Object(&name)])?
        .l()?;
    match iv {
        None => {
            env.call_method(&cipher, "init", "(ILjava/security/Key;)V", &[JValue::Int(1), JValue::Object(&key)])?;
        }
        Some(iv) => {
            let iv = env.byte_array_from_slice(iv)?;
            let spec = env.new_object("javax/crypto/spec/GCMParameterSpec", "(I[B)V", &[JValue::Int(128), JValue::Object(&iv)])?;
            env.call_method(&cipher, "init", "(ILjava/security/Key;Ljava/security/spec/AlgorithmParameterSpec;)V", &[JValue::Int(2), JValue::Object(&key), JValue::Object(&spec)])?;
        }
    }
    let aad = env.byte_array_from_slice(aad)?;
    env.call_method(&cipher, "updateAAD", "([B)V", &[JValue::Object(&aad)])?;
    let input = env.byte_array_from_slice(data)?;
    let output: JByteArray = env.call_method(&cipher, "doFinal", "([B)[B", &[JValue::Object(&input)])?.l()?.into();
    let output = env.convert_byte_array(&output)?;
    let iv: JByteArray = env.call_method(&cipher, "getIV", "()[B", &[])?.l()?.into();
    Ok((env.convert_byte_array(&iv)?, output))
}

impl CredentialVault for KeystoreVault {
    fn store(&self, target: &CredentialTarget, secret: SecretBytes) -> Result<(), E> {
        if secret.is_empty() {
            return Err(E::EmptySecret);
        }
        let (iv, sealed) = self.crypt(target, None, secret.as_bytes())?;
        std::fs::create_dir_all(&self.directory).map_err(|_| E::Unavailable)?;
        let mut file = vec![u8::try_from(iv.len()).map_err(|_| E::Unavailable)?];
        file.extend(iv);
        file.extend(sealed);
        let path = self.path(target);
        let temporary = path.with_extension("tmp");
        std::fs::write(&temporary, file).map_err(|_| E::Unavailable)?;
        std::fs::rename(temporary, path).map_err(|_| E::Unavailable)
    }

    fn read(&self, target: &CredentialTarget) -> Result<SecretLease, E> {
        let file = std::fs::read(self.path(target)).map_err(|error| {
            if error.kind() == std::io::ErrorKind::NotFound { E::NotFound } else { E::Unavailable }
        })?;
        let (&length, rest) = file.split_first().ok_or(E::Unreadable)?;
        if rest.len() <= usize::from(length) {
            return Err(E::Unreadable);
        }
        let (iv, sealed) = rest.split_at(usize::from(length));
        let (_, plain) = self.crypt(target, Some(iv), sealed)?;
        SecretLease::new(plain).map_err(|_| E::Unreadable)
    }

    fn remove(&self, target: &CredentialTarget) -> Result<(), E> {
        match std::fs::remove_file(self.path(target)) {
            Ok(()) => Ok(()),
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(()),
            Err(_) => Err(E::Unavailable),
        }
    }
}
