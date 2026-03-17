use wasm_bindgen::prelude::*;
use serde::{Deserialize, Serialize};
use js_sys::Date;
use web_sys::console;

// pgp crate (from rpgp repository) imports for post-quantum cryptography
use pgp::crypto::hash::HashAlgorithm;
use pgp::crypto::sym::SymmetricKeyAlgorithm;
use pgp::composed::{
    Deserializable, DetachedSignature, KeyType, Message, MessageBuilder,
    SecretKeyParamsBuilder, SignedPublicKey, SignedSecretKey, SubkeyParamsBuilder,
};
use pgp::types::{KeyVersion, Password, KeyDetails};
use rand::SeedableRng;
use rand_chacha::ChaCha8Rng;

#[derive(Serialize, Deserialize)]
pub struct KeyGenerationParams {
    pub user_id: String,
    pub passphrase: String,
}

#[derive(Serialize, Deserialize)]
pub struct KeyPairResult {
    pub key_id: String,
    pub fingerprint: String,
    pub user_id: String,
    pub algorithm: String,
    pub public_key_armored: String,
    pub private_key_armored: String,
    pub created_at: String,
}

#[derive(Serialize, Deserialize)]
pub struct EncryptParams {
    pub recipient_key_armored: String,
    pub plaintext: String,
}

#[derive(Serialize, Deserialize)]
pub struct DecryptParams {
    pub private_key_armored: String,
    pub passphrase: String,
    pub ciphertext: String,
}

#[derive(Serialize, Deserialize)]
pub struct SignParams {
    pub private_key_armored: String,
    pub passphrase: String,
    pub message: String,
}

#[derive(Serialize, Deserialize)]
pub struct VerifyParams {
    pub public_key_armored: String,
    pub signed_message: String,
}

#[derive(Serialize, Deserialize)]
pub struct VerifyResult {
    pub is_valid: bool,
    pub message: String,
}

// Utility function to log to browser console
fn log(s: &str) {
    console::log_1(&s.into());
}

// Initialize panic hook for better error messages in WASM
#[wasm_bindgen(start)]
pub fn init() {
    console_error_panic_hook::set_once();
}

#[wasm_bindgen]
pub fn generate_key_pair(params_json: &str) -> Result<String, JsValue> {
    log("🔑 Generating post-quantum key pair with rpgp (SLH-DSA-256s + ML-KEM-1024 + X448)...");

    let params: KeyGenerationParams = serde_json::from_str(params_json)
        .map_err(|e| JsValue::from_str(&format!("Invalid parameters: {}", e)))?;

    let start_time = Date::now();

    // Use a deterministic RNG for consistent key generation in WASM
    let mut rng = ChaCha8Rng::seed_from_u64(js_sys::Date::now() as u64);

    // Generate a post-quantum key using rpgp with SLH-DSA-256s + ML-KEM-1024+X448
    let passphrase = if params.passphrase.is_empty() {
        None
    } else {
        Some(params.passphrase.clone())
    };

    let key_params = SecretKeyParamsBuilder::default()
        .version(KeyVersion::V6)
        .key_type(KeyType::SlhDsaShake256s)
        .can_sign(true)
        .can_certify(true)
        .primary_user_id(params.user_id.clone())
        .passphrase(passphrase.clone())
        .preferred_symmetric_algorithms(smallvec::smallvec![SymmetricKeyAlgorithm::AES256])
        .preferred_hash_algorithms(smallvec::smallvec![
            HashAlgorithm::Sha3_512,
            HashAlgorithm::Sha512,
            HashAlgorithm::Sha256,
        ])
        .subkey(
            SubkeyParamsBuilder::default()
                .version(KeyVersion::V6)
                .key_type(KeyType::MlKem1024X448)
                .can_encrypt(true)
                .passphrase(passphrase)
                .build()
                .map_err(|e| JsValue::from_str(&format!("Failed to build subkey params: {:?}", e)))?,
        )
        .build()
        .map_err(|e| JsValue::from_str(&format!("Failed to build key params: {:?}", e)))?;

    let secret_key = key_params
        .generate(&mut rng)
        .map_err(|e| JsValue::from_str(&format!("Failed to generate key: {:?}", e)))?;

    // Sign the key to create a certificate
    let password = Password::from(params.passphrase.clone());
    let signed_secret_key = secret_key
        .sign(&mut rng, &password)
        .map_err(|e| JsValue::from_str(&format!("Failed to sign key: {:?}", e)))?;

    // Verify the key
    signed_secret_key
        .verify()
        .map_err(|e| JsValue::from_str(&format!("Failed to verify key: {:?}", e)))?;

    // Get key metadata
    let key_id = hex::encode(signed_secret_key.primary_key.key_id().as_ref()).to_uppercase();
    let fingerprint = hex::encode(signed_secret_key.primary_key.fingerprint().as_ref()).to_uppercase();
    let created_at = chrono::Utc::now().to_rfc3339();

    // Export to armored format
    let private_key_armored = signed_secret_key
        .to_armored_string(Default::default())
        .map_err(|e| JsValue::from_str(&format!("Failed to armor private key: {:?}", e)))?;

    // Convert SignedSecretKey to SignedPublicKey
    let signed_public_key: SignedPublicKey = signed_secret_key.clone().into();
    let public_key_armored = signed_public_key
        .to_armored_string(Default::default())
        .map_err(|e| JsValue::from_str(&format!("Failed to armor public key: {:?}", e)))?;

    let result = KeyPairResult {
        key_id,
        fingerprint,
        user_id: params.user_id,
        algorithm: "SLH-DSA-SHAKE-256s + ML-KEM-1024-X448".to_string(),
        public_key_armored,
        private_key_armored,
        created_at,
    };

    let elapsed = Date::now() - start_time;
    log(&format!("✅ Key pair generated successfully in {:.1}ms", elapsed));

    serde_json::to_string(&result)
        .map_err(|e| JsValue::from_str(&format!("Serialization error: {}", e)))
}

#[wasm_bindgen]
pub fn encrypt_message(params_json: &str) -> Result<String, JsValue> {
    log("🔒 Encrypting message with post-quantum ML-KEM-1024...");

    let params: EncryptParams = serde_json::from_str(params_json)
        .map_err(|e| JsValue::from_str(&format!("Invalid parameters: {}", e)))?;

    // Parse the recipient's public key
    let (public_key, _headers) = SignedPublicKey::from_string(&params.recipient_key_armored)
        .map_err(|e| JsValue::from_str(&format!("Failed to parse public key: {:?}", e)))?;

    // Use a deterministic RNG
    let mut rng = ChaCha8Rng::seed_from_u64(js_sys::Date::now() as u64);

    // Convert plaintext to owned bytes for MessageBuilder
    let plaintext_bytes = params.plaintext.as_bytes().to_vec();

    // Encrypt the message using MessageBuilder
    let mut builder = MessageBuilder::from_bytes("", plaintext_bytes)
        .seipd_v1(&mut rng, SymmetricKeyAlgorithm::AES256);

    // Encrypt to the PQ subkey (should be the first/only subkey)
    if let Some(subkey) = public_key.public_subkeys.first() {
        builder
            .encrypt_to_key(&mut rng, subkey)
            .map_err(|e| JsValue::from_str(&format!("Failed to encrypt: {:?}", e)))?;
    } else {
        return Err(JsValue::from_str("No encryption subkey found"));
    }

    // Convert to armored format
    let ciphertext = builder
        .to_armored_string(&mut rng, Default::default())
        .map_err(|e| JsValue::from_str(&format!("Failed to armor message: {:?}", e)))?;

    log("✅ Message encrypted successfully with post-quantum cryptography");
    Ok(ciphertext)
}

#[wasm_bindgen]
pub fn decrypt_message(params_json: &str) -> Result<String, JsValue> {
    log("🔓 Decrypting message with post-quantum ML-KEM-1024...");

    let params: DecryptParams = serde_json::from_str(params_json)
        .map_err(|e| JsValue::from_str(&format!("Invalid parameters: {}", e)))?;

    // Parse the private key
    let (secret_key, _headers) = SignedSecretKey::from_string(&params.private_key_armored)
        .map_err(|e| JsValue::from_str(&format!("Failed to parse private key: {:?}", e)))?;

    // Parse the encrypted message
    let (encrypted_message, _headers) = Message::from_string(&params.ciphertext)
        .map_err(|e| JsValue::from_str(&format!("Failed to parse ciphertext: {:?}", e)))?;

    // Decrypt the message
    let password = Password::from(params.passphrase);
    let mut decrypted_message = encrypted_message
        .decrypt(&password, &secret_key)
        .map_err(|e| JsValue::from_str(&format!("Failed to decrypt: {:?}", e)))?;

    // Get the plaintext
    let plaintext = decrypted_message
        .as_data_string()
        .map_err(|e| JsValue::from_str(&format!("Failed to get content: {:?}", e)))?;

    log("✅ Message decrypted successfully");
    Ok(plaintext)
}

#[wasm_bindgen]
pub fn sign_message(params_json: &str) -> Result<String, JsValue> {
    log("✍️ Signing message with post-quantum SLH-DSA-256s...");

    let params: SignParams = serde_json::from_str(params_json)
        .map_err(|e| JsValue::from_str(&format!("Invalid parameters: {}", e)))?;

    // Parse the private key
    let (secret_key, _headers) = SignedSecretKey::from_string(&params.private_key_armored)
        .map_err(|e| JsValue::from_str(&format!("Failed to parse private key: {:?}", e)))?;

    // Use a deterministic RNG
    let mut rng = ChaCha8Rng::seed_from_u64(js_sys::Date::now() as u64);

    // Create a signed message using MessageBuilder
    let password = Password::from(params.passphrase);

    // Convert message to owned bytes for MessageBuilder
    let message_bytes = params.message.as_bytes().to_vec();

    let mut builder = MessageBuilder::from_bytes("", message_bytes);
    builder.sign(&*secret_key, password, HashAlgorithm::Sha3_512);

    // Convert to armored format
    let signed_armored = builder
        .to_armored_string(&mut rng, Default::default())
        .map_err(|e| JsValue::from_str(&format!("Failed to armor signature: {:?}", e)))?;

    log("✅ Message signed successfully with SLH-DSA-256s");
    Ok(signed_armored)
}

#[wasm_bindgen]
pub fn create_detached_signature(params_json: &str) -> Result<String, JsValue> {
    log("✍️ Creating detached signature with post-quantum SLH-DSA-256s...");

    let params: SignParams = serde_json::from_str(params_json)
        .map_err(|e| JsValue::from_str(&format!("Invalid parameters: {}", e)))?;

    // Parse the private key
    let (secret_key, _headers) = SignedSecretKey::from_string(&params.private_key_armored)
        .map_err(|e| JsValue::from_str(&format!("Failed to parse private key: {:?}", e)))?;

    // Use a deterministic RNG
    let mut rng = ChaCha8Rng::seed_from_u64(js_sys::Date::now() as u64);

    // Create detached signature
    let password = Password::from(params.passphrase);
    let data = params.message.as_bytes();

    let signature = DetachedSignature::sign_binary_data(
        &mut rng,
        &secret_key.primary_key,
        &password,
        HashAlgorithm::Sha3_512,
        data
    )
    .map_err(|e| JsValue::from_str(&format!("Failed to create signature: {:?}", e)))?;

    // Convert to armored format
    let signature_armored = signature
        .to_armored_string(Default::default())
        .map_err(|e| JsValue::from_str(&format!("Failed to armor signature: {:?}", e)))?;

    log("✅ Detached signature created successfully");
    Ok(signature_armored)
}

#[wasm_bindgen]
pub fn verify_message(params_json: &str) -> Result<String, JsValue> {
    log("🔍 Verifying signature with post-quantum SLH-DSA-256s...");

    let params: VerifyParams = serde_json::from_str(params_json)
        .map_err(|e| JsValue::from_str(&format!("Invalid parameters: {}", e)))?;

    // Parse the public key
    let (public_key, _headers) = SignedPublicKey::from_string(&params.public_key_armored)
        .map_err(|e| JsValue::from_str(&format!("Failed to parse public key: {:?}", e)))?;

    // Parse the signed message
    let (signed_message, _headers) = Message::from_string(&params.signed_message)
        .map_err(|e| JsValue::from_str(&format!("Failed to parse signed message: {:?}", e)))?;

    // Verify the signature
    signed_message
        .verify(&public_key)
        .map_err(|e| JsValue::from_str(&format!("Verification failed: {:?}", e)))?;

    let result = VerifyResult {
        is_valid: true,
        message: "✅ Signature verified successfully with post-quantum SLH-DSA-256s using SHA3-512".to_string(),
    };

    log(&result.message);

    serde_json::to_string(&result)
        .map_err(|e| JsValue::from_str(&format!("Serialization error: {}", e)))
}

// Helper function to validate a public key format
#[wasm_bindgen]
pub fn validate_public_key(armored_key: &str) -> Result<String, JsValue> {
    log("🔍 Validating public key format...");

    match SignedPublicKey::from_string(armored_key) {
        Ok((public_key, _headers)) => {
            let key_id = hex::encode(public_key.primary_key.key_id().as_ref()).to_uppercase();
            let fingerprint = hex::encode(public_key.primary_key.fingerprint().as_ref()).to_uppercase();
            let algorithm = format!("{:?}", public_key.primary_key.algorithm());
            let version = format!("{:?}", public_key.primary_key.version());

            let result = serde_json::json!({
                "valid": true,
                "key_id": key_id,
                "fingerprint": fingerprint,
                "algorithm": algorithm,
                "version": version,
            });

            log("✅ Public key validation successful");
            Ok(result.to_string())
        }
        Err(e) => {
            log(&format!("❌ Public key validation failed: {:?}", e));
            let result = serde_json::json!({
                "valid": false,
                "error": format!("{:?}", e)
            });
            Ok(result.to_string())
        }
    }
}

// Export information about the algorithms and their capabilities
#[wasm_bindgen]
pub fn get_algorithm_info() -> String {
    let info = serde_json::json!({
        "version": "RPGP Post-Quantum v3.0 (draft-ietf-openpgp-pqc-12)",
        "openpgp_version": "RFC 9580 v6",
        "hash_algorithm": {
            "name": "SHA3-512",
            "output_size": 512,
            "description": "SHA-3 (Keccak) cryptographic hash function"
        },
        "signature_algorithm": {
            "name": "SLH-DSA-SHAKE-256s",
            "variant": "SHAKE256 variant (small)",
            "security_level": "NIST Level 3 (256-bit)",
            "type": "Stateless Hash-Based Signature",
            "public_key_size": 64,
            "secret_key_size": 128,
            "signature_size": "~29KB (small variant)",
            "description": "Post-quantum signature scheme based on hash functions (SPHINCS+)",
            "standard": "NIST FIPS 205",
            "algorithm_id": 34
        },
        "encryption_algorithm": {
            "name": "ML-KEM-1024 + X448 (Composite)",
            "security_level": "NIST Level 5",
            "type": "Hybrid Post-Quantum + Classical KEM",
            "mlkem_public_key_size": 1568,
            "mlkem_secret_key_size": 3168,
            "x448_key_size": 56,
            "description": "Combines ML-KEM-1024 (lattice-based) with X448 (elliptic curve) for hybrid security",
            "mlkem_standard": "NIST FIPS 203",
            "x448_standard": "RFC 7748",
            "algorithm_id": 36
        },
        "composite_mode": {
            "signature": "SLH-DSA-SHAKE-256s (stateless hash-based)",
            "encryption": "ML-KEM-1024 + X448 (hybrid lattice + ECC)",
            "rationale": "Provides quantum resistance with classical fallback"
        },
        "implementation": {
            "library": "rpgp with draft-pqc feature",
            "draft_version": "draft-ietf-openpgp-pqc-12",
            "wasm_compatible": true,
            "note": "Real post-quantum cryptography implementation"
        }
    });

    info.to_string()
}
