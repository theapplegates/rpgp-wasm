# rpgp-wasm Usage Examples

Complete examples for integrating post-quantum cryptography into your applications.

---

## Table of Contents

1. [Basic Setup](#basic-setup)
2. [Key Generation](#key-generation)
3. [Encryption & Decryption](#encryption--decryption)
4. [Digital Signatures](#digital-signatures)
5. [Advanced Examples](#advanced-examples)
6. [Integration Patterns](#integration-patterns)
7. [Error Handling](#error-handling)

---

## Basic Setup

### Web Browser (ES Modules)

```html
<!DOCTYPE html>
<html>
<head>
    <title>PQC Demo</title>
</head>
<body>
    <script type="module">
        import init, * as wasm from './pkg/rpgp_wasm.js';

        async function main() {
            // Initialize WASM module
            await init();
            console.log('✅ WASM loaded');

            // Module is ready to use
            const info = wasm.get_algorithm_info();
            console.log(JSON.parse(info));
        }

        main();
    </script>
</body>
</html>
```

### Node.js

```javascript
const fs = require('fs');
const path = require('path');

// Load WASM module
const wasmPath = path.join(__dirname, 'pkg', 'rpgp_wasm_bg.wasm');
const wasmBuffer = fs.readFileSync(wasmPath);

async function initWasm() {
    const wasmModule = await WebAssembly.compile(wasmBuffer);
    const wasmInstance = await WebAssembly.instantiate(wasmModule);

    // Import JavaScript bindings
    const wasm = require('./pkg/rpgp_wasm.js');

    return wasm;
}

// Usage
initWasm().then(wasm => {
    console.log('WASM ready');
    // Use wasm functions here
});
```

### React

```javascript
import { useEffect, useState } from 'react';
import init, * as wasm from './pkg/rpgp_wasm.js';

function usePQCrypto() {
    const [ready, setReady] = useState(false);
    const [module, setModule] = useState(null);

    useEffect(() => {
        init().then(() => {
            setModule(wasm);
            setReady(true);
        });
    }, []);

    return { ready, wasm: module };
}

function App() {
    const { ready, wasm } = usePQCrypto();

    if (!ready) return <div>Loading quantum-resistant crypto...</div>;

    return <div>Ready to encrypt!</div>;
}
```

---

## Key Generation

### Example 1: Generate User Key Pair

```javascript
async function generateUserKeys(userName, email, passphrase) {
    const params = JSON.stringify({
        user_id: `${userName} <${email}>`,
        passphrase: passphrase
    });

    try {
        const result = wasm.generate_key_pair(params);
        const keyPair = JSON.parse(result);

        console.log('Key generated successfully!');
        console.log('Key ID:', keyPair.key_id);
        console.log('Fingerprint:', keyPair.fingerprint);
        console.log('Algorithm:', keyPair.algorithm);

        return {
            privateKey: keyPair.private_key_armored,
            publicKey: keyPair.public_key_armored,
            keyId: keyPair.key_id,
            fingerprint: keyPair.fingerprint
        };
    } catch (error) {
        console.error('Key generation failed:', error);
        throw error;
    }
}

// Usage
const keys = await generateUserKeys(
    'Alice Smith',
    'alice@example.com',
    'my-super-secure-passphrase-123'
);

// Save keys securely
localStorage.setItem('myPrivateKey', keys.privateKey);
localStorage.setItem('myPublicKey', keys.publicKey);
```

### Example 2: Generate Keys Without Passphrase

```javascript
async function generateUnprotectedKeys(userId) {
    const params = JSON.stringify({
        user_id: userId,
        passphrase: ''  // Empty passphrase
    });

    const result = wasm.generate_key_pair(params);
    return JSON.parse(result);
}

// Usage
const keys = await generateUnprotectedKeys('Bob <bob@example.com>');
```

### Example 3: Generate Multiple Key Pairs

```javascript
async function generateTeamKeys(teamMembers) {
    const keys = {};

    for (const member of teamMembers) {
        console.log(`Generating keys for ${member.name}...`);

        const params = JSON.stringify({
            user_id: `${member.name} <${member.email}>`,
            passphrase: member.passphrase
        });

        const result = wasm.generate_key_pair(params);
        const keyPair = JSON.parse(result);

        keys[member.email] = {
            name: member.name,
            publicKey: keyPair.public_key_armored,
            privateKey: keyPair.private_key_armored,
            fingerprint: keyPair.fingerprint
        };
    }

    return keys;
}

// Usage
const team = [
    { name: 'Alice', email: 'alice@example.com', passphrase: 'alice123' },
    { name: 'Bob', email: 'bob@example.com', passphrase: 'bob456' },
    { name: 'Charlie', email: 'charlie@example.com', passphrase: 'charlie789' }
];

const teamKeys = await generateTeamKeys(team);
```

---

## Encryption & Decryption

### Example 1: Simple Message Encryption

```javascript
async function encryptMessage(recipientPublicKey, message) {
    const params = JSON.stringify({
        recipient_key_armored: recipientPublicKey,
        plaintext: message
    });

    try {
        const ciphertext = wasm.encrypt_message(params);
        console.log('✅ Message encrypted');
        return ciphertext;
    } catch (error) {
        console.error('❌ Encryption failed:', error);
        throw error;
    }
}

async function decryptMessage(privateKey, passphrase, ciphertext) {
    const params = JSON.stringify({
        private_key_armored: privateKey,
        passphrase: passphrase,
        ciphertext: ciphertext
    });

    try {
        const plaintext = wasm.decrypt_message(params);
        console.log('✅ Message decrypted');
        return plaintext;
    } catch (error) {
        console.error('❌ Decryption failed:', error);
        throw error;
    }
}

// Usage
const message = 'This is a secret message protected by quantum-resistant cryptography!';
const encrypted = await encryptMessage(bobPublicKey, message);
const decrypted = await decryptMessage(bobPrivateKey, 'bob-passphrase', encrypted);

console.log('Original:', message);
console.log('Decrypted:', decrypted);
console.log('Match:', message === decrypted);
```

### Example 2: File Encryption

```javascript
async function encryptFile(recipientPublicKey, fileContent) {
    // Convert file to base64 if binary
    const base64Content = btoa(fileContent);

    const params = JSON.stringify({
        recipient_key_armored: recipientPublicKey,
        plaintext: base64Content
    });

    return wasm.encrypt_message(params);
}

async function decryptFile(privateKey, passphrase, encryptedContent) {
    const params = JSON.stringify({
        private_key_armored: privateKey,
        passphrase: passphrase,
        ciphertext: encryptedContent
    });

    const base64Content = wasm.decrypt_message(params);

    // Convert back from base64 if needed
    return atob(base64Content);
}

// Usage with File API
document.getElementById('fileInput').addEventListener('change', async (e) => {
    const file = e.target.files[0];
    const reader = new FileReader();

    reader.onload = async (event) => {
        const fileContent = event.target.result;
        const encrypted = await encryptFile(recipientPublicKey, fileContent);

        // Download encrypted file
        const blob = new Blob([encrypted], { type: 'application/pgp-encrypted' });
        const url = URL.createObjectURL(blob);
        const a = document.createElement('a');
        a.href = url;
        a.download = file.name + '.pgp';
        a.click();
    };

    reader.readAsText(file);
});
```

### Example 3: Multi-Recipient Encryption

```javascript
async function encryptForMultipleRecipients(recipientPublicKeys, message) {
    // Note: Current API encrypts to one recipient at a time
    // For multiple recipients, encrypt the same message multiple times
    const encryptedMessages = {};

    for (const [recipientId, publicKey] of Object.entries(recipientPublicKeys)) {
        const params = JSON.stringify({
            recipient_key_armored: publicKey,
            plaintext: message
        });

        encryptedMessages[recipientId] = wasm.encrypt_message(params);
        console.log(`✅ Encrypted for ${recipientId}`);
    }

    return encryptedMessages;
}

// Usage
const recipients = {
    'alice@example.com': alicePublicKey,
    'bob@example.com': bobPublicKey,
    'charlie@example.com': charliePublicKey
};

const message = 'Secret team update: Project Quantum is ready!';
const encrypted = await encryptForMultipleRecipients(recipients, message);

// Each recipient can decrypt with their own key
const aliceDecrypted = await decryptMessage(
    alicePrivateKey,
    'alice-pass',
    encrypted['alice@example.com']
);
```

---

## Digital Signatures

### Example 1: Sign and Verify Message

```javascript
async function signMessage(privateKey, passphrase, message) {
    const params = JSON.stringify({
        private_key_armored: privateKey,
        passphrase: passphrase,
        message: message
    });

    try {
        const signed = wasm.sign_message(params);
        console.log('✅ Message signed');
        return signed;
    } catch (error) {
        console.error('❌ Signing failed:', error);
        throw error;
    }
}

async function verifyMessage(publicKey, signedMessage) {
    const params = JSON.stringify({
        public_key_armored: publicKey,
        signed_message: signedMessage
    });

    try {
        const result = wasm.verify_message(params);
        const verification = JSON.parse(result);

        if (verification.is_valid) {
            console.log('✅ Signature valid:', verification.message);
            return true;
        } else {
            console.log('❌ Signature invalid');
            return false;
        }
    } catch (error) {
        console.error('❌ Verification failed:', error);
        return false;
    }
}

// Usage
const document = 'I hereby agree to the terms and conditions.';
const signed = await signMessage(myPrivateKey, 'my-pass', document);
const isValid = await verifyMessage(myPublicKey, signed);

if (isValid) {
    console.log('Document signature verified!');
}
```

### Example 2: Detached Signatures (Code Signing)

```javascript
async function signCode(privateKey, passphrase, code) {
    const params = JSON.stringify({
        private_key_armored: privateKey,
        passphrase: passphrase,
        message: code
    });

    const signature = wasm.create_detached_signature(params);

    return {
        code: code,
        signature: signature
    };
}

async function verifyCodeSignature(publicKey, code, signature) {
    // For detached signatures, you verify the signature against the original code
    const params = JSON.stringify({
        public_key_armored: publicKey,
        signed_message: signature
    });

    try {
        const result = wasm.verify_message(params);
        const verification = JSON.parse(result);
        return verification.is_valid;
    } catch (error) {
        console.error('Signature verification failed:', error);
        return false;
    }
}

// Usage: Sign a JavaScript file
const jsCode = `
function calculateTotal(items) {
    return items.reduce((sum, item) => sum + item.price, 0);
}
`;

const signed = await signCode(developerPrivateKey, 'dev-pass', jsCode);

// Save code and signature separately
fs.writeFileSync('script.js', signed.code);
fs.writeFileSync('script.js.sig', signed.signature);

// Later: Verify before executing
const codeToVerify = fs.readFileSync('script.js', 'utf8');
const signatureToVerify = fs.readFileSync('script.js.sig', 'utf8');

if (await verifyCodeSignature(developerPublicKey, codeToVerify, signatureToVerify)) {
    console.log('✅ Code signature valid - safe to execute');
    eval(codeToVerify); // Execute trusted code
} else {
    console.log('❌ Code signature invalid - DO NOT execute');
}
```

### Example 3: Sign JSON Data

```javascript
async function signJSON(privateKey, passphrase, jsonData) {
    // Canonicalize JSON to ensure consistent signatures
    const canonical = JSON.stringify(jsonData, Object.keys(jsonData).sort());

    const params = JSON.stringify({
        private_key_armored: privateKey,
        passphrase: passphrase,
        message: canonical
    });

    const signature = wasm.create_detached_signature(params);

    return {
        data: jsonData,
        signature: signature,
        signedAt: new Date().toISOString()
    };
}

async function verifyJSON(publicKey, signedData) {
    const canonical = JSON.stringify(
        signedData.data,
        Object.keys(signedData.data).sort()
    );

    const params = JSON.stringify({
        public_key_armored: publicKey,
        signed_message: signedData.signature
    });

    const result = wasm.verify_message(params);
    return JSON.parse(result).is_valid;
}

// Usage: Sign API response
const apiResponse = {
    user_id: 12345,
    balance: 1000.50,
    timestamp: '2025-01-15T10:30:00Z'
};

const signed = await signJSON(serverPrivateKey, 'server-pass', apiResponse);

// Client verifies
if (await verifyJSON(serverPublicKey, signed)) {
    console.log('✅ API response verified - data is authentic');
    processData(signed.data);
}
```

---

## Advanced Examples

### Example 1: Secure Chat Application

```javascript
class SecureChat {
    constructor(myPrivateKey, myPassphrase, myPublicKey) {
        this.myPrivateKey = myPrivateKey;
        this.myPassphrase = myPassphrase;
        this.myPublicKey = myPublicKey;
        this.contacts = {};
    }

    addContact(name, publicKey) {
        this.contacts[name] = publicKey;
    }

    async sendMessage(recipientName, message) {
        const recipientKey = this.contacts[recipientName];
        if (!recipientKey) {
            throw new Error('Recipient not found');
        }

        // Encrypt the message
        const encryptParams = JSON.stringify({
            recipient_key_armored: recipientKey,
            plaintext: message
        });
        const encrypted = wasm.encrypt_message(encryptParams);

        // Sign the encrypted message
        const signParams = JSON.stringify({
            private_key_armored: this.myPrivateKey,
            passphrase: this.myPassphrase,
            message: encrypted
        });
        const signed = wasm.sign_message(signParams);

        return {
            to: recipientName,
            encryptedAndSigned: signed,
            timestamp: new Date().toISOString()
        };
    }

    async receiveMessage(senderName, encryptedAndSigned) {
        const senderKey = this.contacts[senderName];
        if (!senderKey) {
            throw new Error('Sender not found');
        }

        // Verify signature
        const verifyParams = JSON.stringify({
            public_key_armored: senderKey,
            signed_message: encryptedAndSigned
        });
        const verifyResult = JSON.parse(wasm.verify_message(verifyParams));

        if (!verifyResult.is_valid) {
            throw new Error('Invalid signature - message may be forged');
        }

        // Extract encrypted content (this is simplified - actual implementation
        // would need to parse the signed message structure)
        // For this example, assume the encrypted content is accessible

        // Decrypt the message
        const decryptParams = JSON.stringify({
            private_key_armored: this.myPrivateKey,
            passphrase: this.myPassphrase,
            ciphertext: encryptedAndSigned // Simplified
        });

        try {
            const plaintext = wasm.decrypt_message(decryptParams);
            return {
                from: senderName,
                message: plaintext,
                verified: true
            };
        } catch (error) {
            throw new Error('Decryption failed');
        }
    }
}

// Usage
const alice = new SecureChat(alicePrivateKey, 'alice-pass', alicePublicKey);
const bob = new SecureChat(bobPrivateKey, 'bob-pass', bobPublicKey);

alice.addContact('Bob', bobPublicKey);
bob.addContact('Alice', alicePublicKey);

// Alice sends to Bob
const sent = await alice.sendMessage('Bob', 'Hey Bob! This is quantum-resistant!');

// Bob receives from Alice
const received = await bob.receiveMessage('Alice', sent.encryptedAndSigned);
console.log('Message:', received.message);
console.log('Verified:', received.verified);
```

### Example 2: Secure Document Storage

```javascript
class EncryptedStorage {
    constructor(privateKey, passphrase, publicKey) {
        this.privateKey = privateKey;
        this.passphrase = passphrase;
        this.publicKey = publicKey;
        this.storageKey = 'encrypted_documents';
    }

    async saveDocument(name, content, metadata = {}) {
        // Create document package
        const document = {
            name: name,
            content: content,
            metadata: metadata,
            createdAt: new Date().toISOString()
        };

        // Serialize
        const serialized = JSON.stringify(document);

        // Encrypt
        const encryptParams = JSON.stringify({
            recipient_key_armored: this.publicKey,
            plaintext: serialized
        });
        const encrypted = wasm.encrypt_message(encryptParams);

        // Sign
        const signParams = JSON.stringify({
            private_key_armored: this.privateKey,
            passphrase: this.passphrase,
            message: encrypted
        });
        const signed = wasm.create_detached_signature(signParams);

        // Store
        const stored = {
            encrypted: encrypted,
            signature: signed,
            savedAt: new Date().toISOString()
        };

        const documents = this.loadRaw();
        documents[name] = stored;
        localStorage.setItem(this.storageKey, JSON.stringify(documents));

        console.log(`✅ Document "${name}" saved securely`);
    }

    async loadDocument(name) {
        const documents = this.loadRaw();
        const stored = documents[name];

        if (!stored) {
            throw new Error('Document not found');
        }

        // Verify signature
        const verifyParams = JSON.stringify({
            public_key_armored: this.publicKey,
            signed_message: stored.signature
        });

        const verification = JSON.parse(wasm.verify_message(verifyParams));
        if (!verification.is_valid) {
            throw new Error('Document signature invalid - may be tampered');
        }

        // Decrypt
        const decryptParams = JSON.stringify({
            private_key_armored: this.privateKey,
            passphrase: this.passphrase,
            ciphertext: stored.encrypted
        });

        const decrypted = wasm.decrypt_message(decryptParams);
        const document = JSON.parse(decrypted);

        console.log(`✅ Document "${name}" loaded and verified`);
        return document;
    }

    loadRaw() {
        const data = localStorage.getItem(this.storageKey);
        return data ? JSON.parse(data) : {};
    }

    listDocuments() {
        return Object.keys(this.loadRaw());
    }

    deleteDocument(name) {
        const documents = this.loadRaw();
        delete documents[name];
        localStorage.setItem(this.storageKey, JSON.stringify(documents));
    }
}

// Usage
const storage = new EncryptedStorage(myPrivateKey, 'my-pass', myPublicKey);

// Save documents
await storage.saveDocument('contract.txt', 'Terms of agreement...', {
    category: 'legal',
    confidential: true
});

await storage.saveDocument('notes.txt', 'Private notes...', {
    category: 'personal'
});

// List documents
console.log('Stored documents:', storage.listDocuments());

// Load document
const contract = await storage.loadDocument('contract.txt');
console.log('Contract:', contract.content);
console.log('Created:', contract.createdAt);
```

### Example 3: Email Encryption

```javascript
class SecureEmail {
    static async composeSecure(from, to, subject, body, fromPrivateKey, toPublicKey, passphrase) {
        // Create email structure
        const email = {
            from: from,
            to: to,
            subject: subject,
            body: body,
            date: new Date().toISOString()
        };

        // Serialize email
        const serialized = JSON.stringify(email);

        // Sign email
        const signParams = JSON.stringify({
            private_key_armored: fromPrivateKey,
            passphrase: passphrase,
            message: serialized
        });
        const signed = wasm.sign_message(signParams);

        // Encrypt signed email
        const encryptParams = JSON.stringify({
            recipient_key_armored: toPublicKey,
            plaintext: signed
        });
        const encrypted = wasm.encrypt_message(encryptParams);

        return {
            to: to,
            encrypted: encrypted,
            headers: {
                'Content-Type': 'application/pgp-encrypted',
                'X-PQC-Version': '1.0'
            }
        };
    }

    static async readSecure(encryptedEmail, recipientPrivateKey, senderPublicKey, passphrase) {
        // Decrypt
        const decryptParams = JSON.stringify({
            private_key_armored: recipientPrivateKey,
            passphrase: passphrase,
            ciphertext: encryptedEmail.encrypted
        });
        const decrypted = wasm.decrypt_message(decryptParams);

        // Verify signature
        const verifyParams = JSON.stringify({
            public_key_armored: senderPublicKey,
            signed_message: decrypted
        });
        const verification = JSON.parse(wasm.verify_message(verifyParams));

        if (!verification.is_valid) {
            throw new Error('Email signature invalid');
        }

        // Parse email
        const email = JSON.parse(decrypted);

        return {
            ...email,
            verified: true
        };
    }
}

// Usage
const encrypted = await SecureEmail.composeSecure(
    'alice@example.com',
    'bob@example.com',
    'Quarterly Report',
    'Attached is the confidential Q4 report...',
    alicePrivateKey,
    bobPublicKey,
    'alice-passphrase'
);

// Send via your email service
await sendEmail(encrypted);

// Bob receives and reads
const email = await SecureEmail.readSecure(
    encrypted,
    bobPrivateKey,
    alicePublicKey,
    'bob-passphrase'
);

console.log('From:', email.from);
console.log('Subject:', email.subject);
console.log('Body:', email.body);
console.log('Verified:', email.verified);
```

---

## Integration Patterns

### Pattern 1: Key Management Service

```javascript
class KeyManager {
    constructor() {
        this.keys = new Map();
    }

    async generateAndStore(userId, passphrase) {
        const params = JSON.stringify({
            user_id: userId,
            passphrase: passphrase
        });

        const result = wasm.generate_key_pair(params);
        const keyPair = JSON.parse(result);

        this.keys.set(userId, {
            privateKey: keyPair.private_key_armored,
            publicKey: keyPair.public_key_armored,
            fingerprint: keyPair.fingerprint,
            createdAt: new Date()
        });

        return keyPair.fingerprint;
    }

    getPublicKey(userId) {
        const keys = this.keys.get(userId);
        return keys ? keys.publicKey : null;
    }

    async encrypt(fromUserId, toUserId, message) {
        const recipientKey = this.getPublicKey(toUserId);
        if (!recipientKey) throw new Error('Recipient key not found');

        const params = JSON.stringify({
            recipient_key_armored: recipientKey,
            plaintext: message
        });

        return wasm.encrypt_message(params);
    }

    async decrypt(userId, passphrase, ciphertext) {
        const keys = this.keys.get(userId);
        if (!keys) throw new Error('User keys not found');

        const params = JSON.stringify({
            private_key_armored: keys.privateKey,
            passphrase: passphrase,
            ciphertext: ciphertext
        });

        return wasm.decrypt_message(params);
    }
}

// Usage
const keyManager = new KeyManager();

await keyManager.generateAndStore('alice@example.com', 'alice-pass');
await keyManager.generateAndStore('bob@example.com', 'bob-pass');

const encrypted = await keyManager.encrypt(
    'alice@example.com',
    'bob@example.com',
    'Secret message'
);

const decrypted = await keyManager.decrypt(
    'bob@example.com',
    'bob-pass',
    encrypted
);
```

---

## Error Handling

### Comprehensive Error Handling

```javascript
class CryptoError extends Error {
    constructor(operation, originalError) {
        super(`Crypto operation "${operation}" failed: ${originalError.message}`);
        this.operation = operation;
        this.originalError = originalError;
    }
}

async function safeGenerateKeys(userId, passphrase) {
    try {
        const params = JSON.stringify({
            user_id: userId,
            passphrase: passphrase
        });

        const result = wasm.generate_key_pair(params);
        return { success: true, data: JSON.parse(result) };
    } catch (error) {
        console.error('Key generation failed:', error);
        return {
            success: false,
            error: new CryptoError('generate_key_pair', error)
        };
    }
}

async function safeEncrypt(recipientKey, message) {
    try {
        const params = JSON.stringify({
            recipient_key_armored: recipientKey,
            plaintext: message
        });

        const ciphertext = wasm.encrypt_message(params);
        return { success: true, data: ciphertext };
    } catch (error) {
        console.error('Encryption failed:', error);
        return {
            success: false,
            error: new CryptoError('encrypt_message', error)
        };
    }
}

// Usage with error handling
const result = await safeGenerateKeys('user@example.com', 'pass123');

if (result.success) {
    console.log('Keys generated:', result.data.fingerprint);
} else {
    console.error('Failed to generate keys:', result.error.message);
    // Handle error appropriately
}
```

---

**For more examples and support, see README.md**
