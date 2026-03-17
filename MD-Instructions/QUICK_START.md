# Quick Start Guide

Get started with post-quantum cryptography in under 5 minutes!

---

## 1. Build (30 seconds)

```bash
./build-wasm.sh
```

That's it! This creates a `pkg/` directory with your WASM module.

---

## 2. Test (1 minute)

```bash
# Start a local server
python3 -m http.server 8000

# Open in browser
open http://localhost:8000/test.html
```

Click "Generate PQC Key Pair" and watch quantum-resistant cryptography in action!

---

## 3. Integrate (3 minutes)

### Step 1: Copy pkg/ to your project

```bash
cp -r pkg /path/to/your/project/public/
```

### Step 2: Add to your HTML

```html
<!DOCTYPE html>
<html>
<head>
    <title>My PQC App</title>
</head>
<body>
    <script type="module">
        import init, * as wasm from './pkg/rpgp_wasm.js';

        async function main() {
            // Initialize WASM
            await init();

            // Generate keys
            const params = JSON.stringify({
                user_id: "Paul <me@paulapplegate.com>",
                passphrase: "secure-passphrase"
            });

            const result = wasm.generate_key_pair(params);
            const keys = JSON.parse(result);

            console.log('Generated keys!');
            console.log('Fingerprint:', keys.fingerprint);
            console.log('Algorithm:', keys.algorithm);
        }

        main();
    </script>
</body>
</html>
```

### Step 3: Run it

```bash
python3 -m http.server 8000
open http://localhost:8000/your-file.html
```

---

## Common Tasks

### Generate Keys

```javascript
const params = JSON.stringify({
    user_id: "Paul <me@paulapplegate.com>",
    passphrase: "your-secure-passphrase"
});

const result = wasm.generate_key_pair(params);
const keys = JSON.parse(result);

// Save these securely!
const publicKey = keys.public_key_armored;
const privateKey = keys.private_key_armored;
```

### Encrypt a Message

```javascript
const params = JSON.stringify({
    recipient_key_armored: recipientPublicKey,
    plaintext: "Your secret message"
});

const encrypted = wasm.encrypt_message(params);
console.log('Encrypted:', encrypted);
```

### Decrypt a Message

```javascript
const params = JSON.stringify({
    private_key_armored: yourPrivateKey,
    passphrase: "your-passphrase",
    ciphertext: encryptedMessage
});

const plaintext = wasm.decrypt_message(params);
console.log('Decrypted:', plaintext);
```

### Sign a Message

```javascript
const params = JSON.stringify({
    private_key_armored: yourPrivateKey,
    passphrase: "your-passphrase",
    message: "Document to sign"
});

const signed = wasm.sign_message(params);
console.log('Signed:', signed);
```

### Verify a Signature

```javascript
const params = JSON.stringify({
    public_key_armored: senderPublicKey,
    signed_message: signedMessage
});

const result = wasm.verify_message(params);
const verification = JSON.parse(result);

if (verification.is_valid) {
    console.log('✅ Valid signature!');
} else {
    console.log('❌ Invalid signature!');
}
```

---

## What You Get

### 🔐 Post-Quantum Security

Your data is protected against:
- ✅ Classical computer attacks
- ✅ **Quantum computer attacks** (future-proof!)
- ✅ Harvest now, decrypt later threats

### 🎯 NIST-Standardized Algorithms

- **Signature**: SLH-DSA-256s (FIPS 205) - Hash-based, quantum-resistant
- **Encryption**: ML-KEM-1024 + X448 (FIPS 203) - Lattice + ECC hybrid
- **Hashing**: SHA3-512 (FIPS 202) - Keccak-based

### 📦 Small Integration

- **One file**: `pkg/rpgp_wasm_bg.wasm` (2.3 MB)
- **Zero dependencies**: Everything included
- **Pure JavaScript**: No build step needed in your project

---

## Real-World Example: Secure Chat

```javascript
import init, * as wasm from './pkg/rpgp_wasm.js';

class SecureChat {
    constructor() {
        this.myKeys = null;
        this.contacts = {};
    }

    async initialize(userName, email, passphrase) {
        await init();

        // Generate my keys
        const params = JSON.stringify({
            user_id: `${userName} <${email}>`,
            passphrase: passphrase
        });

        const result = wasm.generate_key_pair(params);
        this.myKeys = JSON.parse(result);

        console.log('✅ Initialized with quantum-resistant keys');
    }

    addContact(name, publicKey) {
        this.contacts[name] = publicKey;
    }

    sendMessage(recipientName, message) {
        const recipientKey = this.contacts[recipientName];

        const params = JSON.stringify({
            recipient_key_armored: recipientKey,
            plaintext: message
        });

        return wasm.encrypt_message(params);
    }

    receiveMessage(encryptedMessage, passphrase) {
        const params = JSON.stringify({
            private_key_armored: this.myKeys.private_key_armored,
            passphrase: passphrase,
            ciphertext: encryptedMessage
        });

        return wasm.decrypt_message(params);
    }
}

// Usage
const chat = new SecureChat();
await chat.initialize('Alice', 'alice@example.com', 'alice-pass');

// Add Bob's public key
chat.addContact('Bob', bobPublicKey);

// Send encrypted message
const encrypted = chat.sendMessage('Bob', 'Hi Bob! This is quantum-safe!');

// Bob receives and decrypts
const decrypted = chat.receiveMessage(encrypted, 'alice-pass');
console.log('Message:', decrypted);
```

---

## Performance Expectations

| Operation | Time | Notes |
|-----------|------|-------|
| Key Generation | ~200ms | One-time setup |
| Encryption | ~30ms | Fast hybrid encryption |
| Decryption | ~30ms | Fast decryption |
| Signing | ~100ms | Larger signatures (~29KB) |
| Verification | ~50ms | Hash-based verification |

*Times are approximate, vary by hardware*

---

## Troubleshooting

### "Failed to load WASM module"
- ✅ Serve via HTTP (`python3 -m http.server`)
- ❌ Don't use `file://` protocol

### "Module not found"
- ✅ Check path to `./pkg/rpgp_wasm.js`
- ✅ Verify `pkg/` directory exists

### "Invalid parameters"
- ✅ Use `JSON.stringify()` for all params
- ✅ Check required fields (user_id, passphrase, etc.)

### Build fails
```bash
# Update Rust
rustup update stable

# Add WASM target
rustup target add wasm32-unknown-unknown

# Install wasm-pack
curl https://rustwasm.github.io/wasm-pack/installer/init.sh -sSf | sh
```

---

## Next Steps

1. **Read the full README.md** for detailed documentation
2. **Check USAGE_EXAMPLES.md** for advanced patterns
3. **Review test.html** for interactive examples
4. **Explore CLAUDE.md** for development guidelines

---

## Security Reminder

⚠️ **Important**: This uses **real post-quantum cryptography**, but:

1. Store private keys securely (never expose in code)
2. Use strong passphrases (20+ characters)
3. This is based on draft-ietf-openpgp-pqc-12 (subject to changes)
4. Test thoroughly before production use

---

## Get Help

- 📖 Full documentation: `README.md`
- 💻 Code examples: `USAGE_EXAMPLES.md`
- 🧪 Interactive tests: `test.html`
- 🔧 Development: `CLAUDE.md`
- 🏗️ Build info: `BUILD_SUCCESS_SUMMARY.md`

---

**🎉 You're ready to build quantum-resistant applications!**

*Protecting data from threats that don't exist yet* 🛡️
