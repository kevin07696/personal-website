// RAG chat inference worker — runs Whisper (STT) and Piper (TTS)
// off the main thread. Loaded as `type: 'module'` so we can use
// dynamic imports of Transformers.js and piper-tts-web from a CDN.

const TRANSFORMERS_URL = 'https://cdn.jsdelivr.net/npm/@huggingface/transformers@3.0.2';
const STT_MODEL = 'Xenova/whisper-tiny.en';
const PIPER_LIB_URL = 'https://cdn.jsdelivr.net/npm/@mintplex-labs/piper-tts-web@1.0.4/+esm';

let transcriberPromise = null;
let ttsPromise = null;

async function probeWebGPU() {
    if (typeof navigator === 'undefined' || !('gpu' in navigator)) return false;
    try {
        const adapter = await navigator.gpu.requestAdapter();
        return !!adapter;
    } catch (e) {
        return false;
    }
}

function loadStt() {
    if (transcriberPromise) return transcriberPromise;
    const attempt = (async () => {
        const { pipeline, env } = await import(TRANSFORMERS_URL);
        env.allowLocalModels = false;
        const useWebGPU = await probeWebGPU();
        const onProgress = (p) => {
            if (p.status === 'progress' && p.file && p.file.endsWith('.onnx')) {
                postMessage({ type: 'stt-progress', progress: Math.round(p.progress || 0) });
            }
        };
        if (useWebGPU) {
            try {
                return await pipeline('automatic-speech-recognition', STT_MODEL, {
                    device: 'webgpu',
                    dtype: 'fp32',
                    progress_callback: onProgress,
                });
            } catch (e) {
                postMessage({ type: 'stt-warn', message: 'WebGPU STT failed, falling back to WASM' });
            }
        }
        return pipeline('automatic-speech-recognition', STT_MODEL, { progress_callback: onProgress });
    })();
    attempt.then(() => postMessage({ type: 'stt-loaded' }));
    attempt.catch((e) => {
        transcriberPromise = null;
        postMessage({ type: 'stt-error', message: String(e?.message || e) });
    });
    transcriberPromise = attempt;
    return attempt;
}

const PIPER_VOICE = 'en_US-amy-medium';

function loadTts() {
    if (ttsPromise) return ttsPromise;
    const attempt = (async () => {
        const piper = await import(PIPER_LIB_URL);
        try {
            await piper.predict({ voiceId: PIPER_VOICE, text: 'ok' }, (p) => {
                if (p && typeof p.loaded === 'number' && p.total) {
                    postMessage({ type: 'tts-progress', progress: Math.round((p.loaded / p.total) * 100) });
                }
            });
        } catch (e) {
            postMessage({ type: 'tts-warn', message: 'pre-warm failed: ' + (e?.message || e) });
        }
        return piper;
    })();
    attempt.then(() => postMessage({ type: 'tts-loaded' }));
    attempt.catch((e) => {
        ttsPromise = null;
        postMessage({ type: 'tts-error', message: String(e?.message || e) });
    });
    ttsPromise = attempt;
    return attempt;
}

async function transcribe(id, audio) {
    try {
        const transcriber = await loadStt();
        const result = await transcriber(audio);
        postMessage({ type: 'transcribed', id, text: (result?.text || '').trim() });
    } catch (e) {
        postMessage({ type: 'transcribe-error', id, message: String(e?.message || e) });
    }
}

function chunkText(text, maxLen = 200) {
    const sentences = text.split(/(?<=[.!?])\s+/).filter(s => s.trim());
    const chunks = [];
    let current = '';
    for (const s of sentences) {
        if ((current + ' ' + s).trim().length > maxLen && current) {
            chunks.push(current.trim());
            current = s;
        } else {
            current = (current + ' ' + s).trim();
        }
    }
    if (current.trim()) chunks.push(current.trim());
    return chunks.length ? chunks : [text];
}

function decodePiperWav(buffer) {
    const view = new DataView(buffer);
    const sampleRate = view.getUint32(24, true);
    const bitsPerSample = view.getUint16(34, true);
    let dataOffset = 12;
    while (dataOffset < view.byteLength - 8) {
        const id = String.fromCharCode(view.getUint8(dataOffset), view.getUint8(dataOffset+1), view.getUint8(dataOffset+2), view.getUint8(dataOffset+3));
        const size = view.getUint32(dataOffset + 4, true);
        if (id === 'data') {
            dataOffset += 8;
            const samplesCount = size / (bitsPerSample / 8);
            const out = new Float32Array(samplesCount);
            if (bitsPerSample === 16) {
                for (let i = 0; i < samplesCount; i++) out[i] = view.getInt16(dataOffset + i * 2, true) / 32768;
            } else if (bitsPerSample === 32) {
                for (let i = 0; i < samplesCount; i++) out[i] = view.getFloat32(dataOffset + i * 4, true);
            }
            return { samples: out, sampleRate };
        }
        dataOffset += 8 + size;
    }
    return null;
}

async function speak(id, text) {
    try {
        const piper = await loadTts();
        for (const piece of chunkText(text)) {
            const blob = await piper.predict({ voiceId: PIPER_VOICE, text: piece });
            const buf = await blob.arrayBuffer();
            const decoded = decodePiperWav(buf);
            if (decoded) {
                postMessage({ type: 'audio-chunk', id, samples: decoded.samples, sampleRate: decoded.sampleRate }, [decoded.samples.buffer]);
            }
        }
        postMessage({ type: 'audio-end', id });
    } catch (e) {
        postMessage({ type: 'speak-error', id, message: String(e?.message || e) });
    }
}

self.onmessage = (e) => {
    const msg = e.data;
    if (!msg || !msg.type) return;
    switch (msg.type) {
        case 'load-stt': loadStt(); break;
        case 'load-tts': loadTts(); break;
        case 'transcribe': transcribe(msg.id, msg.audio); break;
        case 'speak': speak(msg.id, msg.text); break;
    }
};
