const { open } = window.__TAURI__.dialog;

let AUTO_DOWNLOAD_ENABLED = true;
let MAX_AUTO_DOWNLOAD_BYTES = 10_485_760;
let VIDEO_QUALITY = 'balanced';
/** Smallest selectable auto-download limit; also the value a migrated-off account lands on. */
const AUTO_DOWNLOAD_MIN_BYTES = 1_048_576;

/** Set of attachment IDs currently being downloaded — prevents duplicate download requests */
const downloadingAttachmentIds = new Set();

/** Downloads a failure or a restart left part-way: attachment id → { offset, total }. */
const pausedDownloads = new Map();

/** Refill the paused set from this account's partial files. */
async function loadPausedDownloads() {
    pausedDownloads.clear();
    try {
        const paused = await invoke('get_paused_downloads');
        for (const [id, at] of Object.entries(paused || {})) pausedDownloads.set(id, at);
    } catch (_) {}
}


/**
 * Platform features retrieved from the backend
 * @typedef {Object} PlatformFeatures
 * @property {boolean} transcription - Whether transcriptions are enabled
 * @property {"android" | "ios" | "macos" | "windows" | "linux" | "unknown"} os - The operating system
 * @property {boolean} is_mobile - Whether the platform is mobile (Android or iOS)
 * @property {boolean} debug_mode - Whether the app is running in debug/development mode
 * @property {string|null} media_url - Localhost media server URL prefix (Android only)
 * @property {boolean} players - Whether this build can host an embedded video player
 */

/** @type {PlatformFeatures} */
let platformFeatures = null;

/** Cached so revisiting Settings doesn't re-build a circuit unless the user
 *  explicitly hits New (or Tor reconnects, which clears this flag). */
let _torCircuitsLoaded = false;
let _torCircuitsLoading = false;

/** Tor is down or not in use: the next connect builds and shows a fresh circuit. */
function forgetTorCircuits() {
    _torCircuitsLoaded = false;
}

/** Whether Tor is the network in use and connected. */
function torRunning() {
    const view = VectorSvelte.transportState().view;
    return !!view && view.kind === 'tor' && !!view.ready;
}

/**
 * Fetch the current circuit's hops. First call (or after Refresh) actually builds
 * a circuit through Arti, which can take a few seconds — the list shows a loading
 * state meanwhile.
 */
async function loadTorCircuits(forceRefresh = false, forceNewCircuit = false) {
    if (_torCircuitsLoading) return;
    if (_torCircuitsLoaded && !forceRefresh) return;
    _torCircuitsLoading = true;
    VectorSvelte.setTorCircuits({ phase: 'loading', hops: [], host: '', error: '' });
    try {
        const c = await invoke('tor_get_circuits', { forceNew: forceNewCircuit });
        VectorSvelte.setTorCircuits(circuitView(c));
        _torCircuitsLoaded = true;
    } catch (err) {
        console.warn('[Tor] tor_get_circuits failed:', err);
        VectorSvelte.setTorCircuits({ phase: 'error', hops: [], host: '', error: String(err) });
    } finally {
        _torCircuitsLoading = false;
    }
}

function circuitView(c) {
    return { phase: 'ok', hops: Array.isArray(c?.hops) ? c.hops : [], host: c?.host || '', count: c?.circuits || 0, hosts: c?.hosts || 0, error: '' };
}

/** Multi-circuit's count moves as hosts are contacted: re-read it quietly, no loading state. */
async function refreshTorCircuitCount() {
    if (_torCircuitsLoading) return;
    try { VectorSvelte.setTorCircuits(circuitView(await invoke('tor_get_circuits', { forceNew: false }))); } catch (_) { /* the next tick retries */ }
}

/** Hydrate the bridges editor from the backend. */
async function loadTorBridges() {
    try {
        const cur = await invoke('tor_get_bridges');
        const lines = (cur && cur.lines) || '';
        VectorSvelte.setSettingsScreen({ bridges: { enabled: !!(cur && cur.enabled), lines, saved: lines, status: '', statusClass: '' } });
        refreshObfs4Banner(lines);
    } catch (e) {
        console.warn('[Tor] tor_get_bridges failed:', e);
    }
}

function _bridgesStatus(status, statusClass = '') {
    VectorSvelte.setSettingsScreen({ bridges: { status, statusClass } });
}

/**
 * The toggle is itself the apply for the on/off state: flipping it persists and
 * reconfigures at once, so Tor never keeps using bridges the user switched off.
 * Content edits still need Apply.
 */
async function setTorBridgesEnabled(enabled) {
    const b = VectorSvelte.settingsScreen().bridges;
    // Off, Tor has nothing to reconnect: the choice is only saved for the next start.
    const running = torRunning();
    VectorSvelte.setSettingsScreen({ bridges: { enabled } });
    refreshObfs4Banner(b.lines);
    // On with nothing typed yet: expand and wait for Apply, skipping a wasted reconfigure.
    if (enabled && !b.lines.trim()) { _bridgesStatus(running ? 'Add bridge lines, then Apply.' : 'Add bridge lines, then Save.'); return; }

    VectorSvelte.setSettingsScreen({ bridges: { busy: true } });
    VectorSvelte.setTransportLocked(true);
    if (running) _bridgesStatus(enabled ? 'Enabling bridges, reconnecting…' : 'Disabling bridges, reconnecting…');
    try {
        await invoke('tor_set_bridges', { enabled, lines: b.lines });
        // The toggle persisted the text as a side effect, so Apply has nothing left to do.
        VectorSvelte.setSettingsScreen({ bridges: { saved: b.lines } });
        if (running) {
            // tor_set_bridges already cycled relays; a forced new circuit would cycle them twice.
            try { await loadTorCircuits(true, false); } catch (_) {}
            _bridgesStatus(enabled ? 'Bridges enabled. Tor reconnected.' : 'Bridges disabled. Tor reconnected directly.', 'is-ok');
        } else {
            _bridgesStatus(enabled ? 'Bridges on. Tor will connect through them.' : 'Bridges off. Tor will connect directly.', 'is-ok');
        }
    } catch (err) {
        console.error('[Tor] tor_set_bridges (toggle) failed:', err);
        // Roll back to the backend's unchanged state; the body stays open to show the error.
        VectorSvelte.setSettingsScreen({ bridges: { enabled: !enabled } });
        _bridgesStatus(`Failed: ${err}`, 'is-error');
    } finally {
        VectorSvelte.setSettingsScreen({ bridges: { busy: false } });
        VectorSvelte.setTransportLocked(false);
    }
}

/** The editor's text changed: clear a stale result line and re-check the obfs4 hint. */
function onTorBridgesInput() {
    _bridgesStatus('');
    refreshObfs4Banner(VectorSvelte.settingsScreen().bridges.lines);
}

/** Persist the editor and restart Tor on the new bridges. The main toggle locks meanwhile. */
async function applyTorBridges() {
    const b = VectorSvelte.settingsScreen().bridges;
    const running = torRunning();
    VectorSvelte.setSettingsScreen({ bridges: { busy: true } });
    VectorSvelte.setTransportLocked(true);
    _bridgesStatus(running ? 'Applying & reconnecting…' : 'Saving…');
    try {
        const res = await invoke('tor_set_bridges', { enabled: b.enabled, lines: b.lines });
        VectorSvelte.setSettingsScreen({ bridges: { saved: b.lines } });
        if (!running) {
            _bridgesStatus('Bridges saved. Tor will use them.', 'is-ok');
            return;
        }
        try { await loadTorCircuits(true, false); } catch (_) {}
        _bridgesStatus(res && res.enabled ? 'Bridges applied. Tor reconnected.' : 'Bridges saved. Tor will use them.', 'is-ok');
    } catch (err) {
        console.error('[Tor] tor_set_bridges failed:', err);
        _bridgesStatus(`Failed: ${err}`, 'is-error');
    } finally {
        VectorSvelte.setSettingsScreen({ bridges: { busy: false } });
        VectorSvelte.setTransportLocked(false);
    }
}

/**
 * The obfs4 install hint shows when the bridge lines include an obfs4 entry and
 * obfs4proxy is not on the system. Only the latest check may write: fast typing
 * fires several, and an older "missing" result must not land on newer text.
 */
let _obfs4BannerGen = 0;
async function refreshObfs4Banner(text) {
    const myGen = ++_obfs4BannerGen;
    const hasObfs4 = (text || '').split(/\r?\n/).some(l => l.trim().toLowerCase().startsWith('obfs4 '));
    const setHint = (hint) => VectorSvelte.setSettingsScreen({ bridges: { obfs4Hint: hint } });
    if (!hasObfs4) { setHint(''); return; }
    let status;
    try {
        status = await invoke('tor_check_obfs4_proxy');
    } catch (_) {
        if (myGen === _obfs4BannerGen) setHint('');
        return;
    }
    if (myGen !== _obfs4BannerGen) return;
    if (status && status.installed) { setHint(''); return; }
    const os = (platformFeatures && platformFeatures.os) || 'unknown';
    switch (os) {
        case 'macos': setHint('<code>brew install obfs4proxy</code>'); break;
        case 'linux': setHint('<code>apt install obfs4proxy</code> (or your distro\'s package manager)'); break;
        case 'windows': setHint('download from torproject.org and add to PATH'); break;
        default: setHint('install <code>obfs4proxy</code> for your platform'); break;
    }
}

/**
 * Returns a URL suitable for media element `src` attributes.
 * On Android, uses the localhost media server (HTTP Range support for seeking/streaming).
 * On other platforms, uses the standard Tauri asset protocol.
 * @param {string} filePath - Absolute file path on disk
 * @returns {string} URL for use in media element src
 */
function mediaUrl(filePath) {
    if (filePath?.startsWith('vmedia:')) return convertFileSrc(filePath);
    const cached = vcacheSrc(filePath);
    if (cached) return cached;
    if (platformFeatures && platformFeatures.media_url) {
        return `${platformFeatures.media_url}/${encodeURIComponent(filePath)}`;
    }
    return convertFileSrc(filePath);
}

/**
 * A src for a backend ref or a path: media held in memory through `vmedia`, a file through
 * `legacy` (the asset protocol unless a caller needs Range).
 * @param {string} ref - `vmedia:<hash>` or an absolute file path
 * @param {(path: string) => string} [legacy]
 * @returns {string}
 */
function refSrc(ref, legacy = convertFileSrc) {
    if (ref && ref.startsWith('vmedia:') && platformFeatures?.vmedia) {
        return `${platformFeatures.vmedia}/${ref.slice(7)}`;
    }
    return legacy(ref);
}

/**
 * Fetch platform features from the backend
 */
async function fetchPlatformFeatures() {
    platformFeatures = await invoke("get_platform_features");
    VectorSvelte.setPlayersSupported(platformFeatures.players);
    // Touch surfaces key off `.mobile` for gesture-driven affordances
    // (long-press menus, swipe-to-reply, bigger hit targets).
    document.body.classList.toggle('mobile', !!platformFeatures.is_mobile);
    if (platformFeatures.storage === 'session' || platformFeatures.storage === 'memory') {
        VectorSvelte.patchLogin({
            privateNote: platformFeatures.storage === 'session'
                ? 'Private browser: Vector keeps this session until the browser closes. You sign in again next time.'
                : 'Private browser: Vector keeps nothing here, so a reload or closing the tab signs you out.',
        });
    }
}

/**
 * @type {VoiceTranscriptionUI}
 */
let cTranscriber = null;

class VoiceSettings {
    constructor() {
        this.models = [];
        this.selectedModel = 'small';
    }

    get autoTranslate() { return VectorSvelte.voiceState().autoTranslate; }
    get autoTranscribe() { return VectorSvelte.voiceState().autoTranscribe; }

    async initVoiceSettings() {
        if (!platformFeatures.transcription) return;
        VectorSvelte.setSettingsHandlers('voice', {
            formatBytes,
            explain: (kind) => popupConfirm(...VOICE_EXPLAINERS[kind], true),
            setTranslate: async (on) => {
                VectorSvelte.setVoice({ autoTranslate: on });
                await saveWhisperAutoTranslate(on);
            },
            setTranscribe: async (on) => {
                VectorSvelte.setVoice({ autoTranscribe: on });
                await saveWhisperAutoTranscribe(on);
            },
            selectModel: (name) => this.setSelectedModel(name),
            download: () => this.downloadModel(this.selectedModel),
            deleteModel: () => this.deleteSelectedModel(),
            cancelDownload: () => invoke('cancel_whisper_download'),
        });
        VectorSvelte.setSettingsScreen({ platform: { voice: true } });

        // A saved model that no longer exists keeps the pick loadWhisperModels made.
        const strModelID = await loadChosenWhisperModel() || this.selectedModel;
        if (this.models.some(m => m.model.name === strModelID)) {
            this.selectedModel = strModelID;
        } else {
            await saveChosenWhisperModel(this.selectedModel);
        }
        VectorSvelte.setVoice({
            supported: true,
            selected: this.selectedModel,
            autoTranslate: await loadWhisperAutoTranslate(),
            autoTranscribe: await loadWhisperAutoTranscribe(),
        });
    }

    async loadWhisperModels() {
        VectorSvelte.setVoice({ loading: true, error: '' });
        try {
            const [deviceMemory, models] = await Promise.all([
                invoke('get_device_memory'),
                invoke('list_models'),
            ]);
            this.models = models;
            const deviceMemoryMB = deviceMemory > 0 ? deviceMemory / (1024 * 1024) : Infinity;
            const modelHierarchy = this.models
                .slice()
                .sort((a, b) => a.model.size - b.model.size)
                .map(m => m.model.name);
            const canRun = (m) => deviceMemoryMB >= (m.model.ram_required || 0);

            // Keep the selection while it is downloaded and runnable; otherwise fall back.
            const current = this.models.find(m => m.model.name === this.selectedModel);
            if (!(current && current.downloaded && canRun(current))) {
                this.selectedModel = this.findBestFallbackModel(this.selectedModel, modelHierarchy);
            }
            VectorSvelte.setVoice({
                models: this.models,
                memoryMB: deviceMemoryMB,
                recommended: this.findBestModelForDevice(deviceMemoryMB),
                selected: this.selectedModel,
                loading: false,
            });
        } catch (error) {
            console.error('Failed to load models:', error);
            VectorSvelte.setVoice({ loading: false, error: `Error: ${error.message}` });
        }
    }

    /** The best model for the device's RAM: small > base > tiny, else the smallest listed. */
    findBestModelForDevice(deviceMemoryMB) {
        const preferred = ['small', 'base', 'tiny'];
        for (const name of preferred) {
            const model = this.models.find(m => m.model.name === name);
            if (model && deviceMemoryMB >= (model.model.ram_required || 0)) {
                return name;
            }
        }
        return this.models.length > 0 ? this.models[0].model.name : 'small';
    }

    async deleteSelectedModel() {
        const modelName = this.selectedModel;
        if (!modelName) return;
        const confirmDelete = await popupConfirm(
            'Delete Model?',
            `Are you sure you want to delete the "${modelName}" model? This will free up disk space but you'll need to download it again to use it.`,
            false,
            '',
            'vector_warning.svg'
        );
        if (!confirmDelete) return;
        try {
            await invoke('delete_whisper_model', { modelName });
            await this.loadWhisperModels();
            showToast('Model Deleted');
        } catch (error) {
            console.error('Failed to Delete Model:', error);
            await popupConfirm('Deletion Failed', `Could not Delete Model: ${escapeHtml(String(error.message))}`, true, '', 'vector_warning.svg');
        }
    }

    async downloadModel(modelName) {
        const model = this.models.find(m => m.model.name === modelName);
        if (!model || model.downloaded || model.downloading) return;
        model.downloading = true;
        VectorSvelte.setVoice({ error: '', download: { progress: '0%' } });
        try {
            await invoke('download_whisper_model', { modelName });
            model.downloaded = true;
            model.downloading = false;
            VectorSvelte.setVoice({ download: null });
            await this.loadWhisperModels();
        } catch (error) {
            model.downloading = false;
            const isCancelled = String(error).includes('cancelled');
            if (!isCancelled) console.error('Download failed:', error);
            VectorSvelte.setVoice({ download: null, error: isCancelled ? '' : `Download failed: ${String(error)}` });
        }
    }

    async setSelectedModel(modelName) {
        this.selectedModel = modelName;
        VectorSvelte.setVoice({ selected: modelName });
        await saveChosenWhisperModel(modelName);
    }

    /**
     * The best fallback when the current selection is gone: the next larger downloaded
     * model, else the next smaller, else small, else the largest downloaded.
     * @param {string} deletedModel
     * @param {string[]} modelHierarchy - model names, smallest to largest
     */
    findBestFallbackModel(deletedModel, modelHierarchy) {
        const downloadedModels = this.models.filter(m => m.downloaded);
        if (downloadedModels.length === 0) return 'small';
        const has = (name) => downloadedModels.some(m => m.model.name === name);
        if (deletedModel && modelHierarchy.includes(deletedModel)) {
            const deletedIndex = modelHierarchy.indexOf(deletedModel);
            for (let i = deletedIndex + 1; i < modelHierarchy.length; i++) if (has(modelHierarchy[i])) return modelHierarchy[i];
            for (let i = deletedIndex - 1; i >= 0; i--) if (has(modelHierarchy[i])) return modelHierarchy[i];
        }
        if (has('small')) return 'small';
        for (let i = modelHierarchy.length - 1; i >= 0; i--) if (has(modelHierarchy[i])) return modelHierarchy[i];
        return 'small';
    }
}

const VOICE_EXPLAINERS = {
    model: ['Vector Voice AI Model', 'The Vector Voice AI model <b>determines the Quality of your transcriptions.</b><br><br>A larger model will provide more accurate transcriptions & translations, but require more Disk Space, Memory and CPU power to run.'],
    translate: ['Vector Voice Translations', 'Vector Voice AI can <b>automatically detect non-English languages and translate them in to English text for you.</b><br><br>You can decide whether Vector Voice transcribes in to their native spoken language, or instead translates in to English on your behalf.'],
    transcribe: ['Vector Voice Transcriptions', 'Vector Voice AI can <b>automatically transcribe incoming Voice Messages</b> for immediate reading, without needing to listen.<br><br>You can decide whether Vector Voice transcribes automatically, or if you prefer to transcribe each message explicitly.'],
};

/**
 * A GUI wrapper to ask the user for a username, and apply it both
 * in-app and on the Nostr network.
 */
async function askForUsername() {
    const strUsername = await popupConfirm('Choose a Username', 'This lets Vector users identify you easier!', false, 'New Username');
    if (!strUsername) return;

    // Display the change immediately
    const cProfile = arrProfiles.find(a => a.mine);
    const oldName = cProfile.name;
    cProfile.name = strUsername;
    renderCurrentProfile(cProfile);
    if (VectorSvelte.paneShown('profile')) renderProfileTab(cProfile);

    // Send out the metadata update
    try {
        const success = await invoke("update_profile", { name: strUsername, avatar: "", banner: "", about: "" });
        if (!success) {
            cProfile.name = oldName;
            renderCurrentProfile(cProfile);
            if (VectorSvelte.paneShown('profile')) renderProfileTab(cProfile);
            await popupConfirm('Username Update Failed!', 'Failed to broadcast profile update to the network.', true, '', 'vector_warning.svg');
        }
    } catch (e) {
        cProfile.name = oldName;
        renderCurrentProfile(cProfile);
        if (VectorSvelte.paneShown('profile')) renderProfileTab(cProfile);
        await popupConfirm('Username Update Failed!', escapeHtml(String(e)), true, '', 'vector_warning.svg');
    }
}

/**
 * Set the user's "About Me" field on the Nostr network.
 * @param {string} about - The new 'About Me' text to be set for the user
 */
async function setAboutMe(about) {
    // Send out the metadata update
    try {
        await invoke("update_profile", { name: "", avatar: "", banner: "", about: about });
    } catch (e) {
        await popupConfirm('About Me Update Failed!', 'An error occurred while updating your "About Me", the change may not have committed to the network, you can re-try any time.', true, '', 'vector_warning.svg');
    }
}

/**
 * A GUI wrapper to ask the user for a status, and apply it both
 * in-app and on the Nostr network.
 */
async function askForStatus() {
    openStatusDialog(arrProfiles.find(a => a.mine));
}

/** The Status field's mini composer: the chat composer module with the
 *  emoji-only grammar (inline emoji, no markdown/mentions). Lazy singleton in
 *  the host the dialog hands over: the dialog is permanent, so the instance is too. */
let _statusComposer = null;
let _statusHost = null;
function _ensureStatusComposer() {
    if (_statusComposer) return _statusComposer;
    _statusComposer = createRichComposer(_statusHost, {
        placeholder: "What's happening?",
        emojiOnly: true,
        resolveEmoji: cmpResolvePackEmoji,
        bindEmojiImg: cmpBindEmojiImg,
    });
    return _statusComposer;
}

// The dialog's handlers belong to one open at a time; the component routes through here.
let _statusSession = null;
VectorSvelte.setScreen('statusDialog', {
        h: {
            composerHost: (el) => { _statusHost = el; },
            renderPreview: (node, text) => {
                node.textContent = text || 'No status';
                if (text) {
                    twemojify(node);
                    renderCustomEmojiShortcodes(node, equippedEmojiTags());
                }
            },
            emoji: (e) => _statusSession?.emoji(e),
            save: () => _statusSession?.save(),
            clear: () => _statusSession?.clear(),
            close: () => _statusSession?.close(),
            backdrop: () => _statusSession?.backdrop(),
            key: (e) => _statusSession?.key(e),
        },
});

/** Open the Status dialog prefilled with the current status. Emoji come from
 *  the shared Emoji Panel in status mode (GIFs hidden); the live row renders
 *  your avatar + the exact pill other users will see. While the panel is
 *  open the card glides to the upper third so both stay fully visible. */
function openStatusDialog(cProfile) {
    const strCurrent = cProfile?.status?.title || '';
    const input = _ensureStatusComposer();
    const dialog = VectorSvelte.statusDialog;

    const updatePreview = () => {
        // Statuses are one line, 120 chars: the composer itself has no
        // maxlength, so sanitize the model on every edit.
        const clean = input.value.replace(/\n/g, ' ').slice(0, 120);
        if (clean !== input.value) input.value = clean;
        const txt = clean.trim();
        const remaining = 120 - clean.length;
        dialog.patch({
            text: txt, empty: !txt,
            count: remaining <= 30 ? String(remaining) : '', low: remaining <= 10,
        });
    };

    const insertIntoStatus = (text) => {
        const start = input.selectionStart ?? input.value.length;
        const end = input.selectionEnd ?? start;
        const before = input.value.slice(0, start);
        const after = input.value.slice(end);
        const space = before && !/\s$/.test(before) ? ' ' : '';
        input.value = (before + space + text + after).slice(0, 120);
        const pos = Math.min((before + space + text).length, input.value.length);
        input.setSelectionRange(pos, pos);
        input.focus();
        updatePreview();
    };

    // Card position tracks the panel: glide up while it's open, recentre when
    // it closes, whichever path closed it (close, outside tap, select).
    const unwatchPanel = VectorSvelte.onPickerVisibility((open) => dialog.patch({ panelOpen: open }));

    const close = () => {
        if (dialog.closing()) return;
        unwatchPanel();
        _emojiPanelTarget = null;
        closeEmojiPanel();
        popBack('status-dialog');
        _statusSession = null;
        dialog.patch({ panelOpen: false });
        dialog.close();
    };

    _statusSession = {
        close,
        key: (e) => {
            if (e.key === 'Escape') {
                if (VectorSvelte.pickerVisible()) closeEmojiPanel();
                else close();
            }
        },
        emoji: (e) => {
            // stopPropagation: the document-level click delegate would otherwise
            // run the panel's open/close toggle against this same click.
            e.stopPropagation();
            if (VectorSvelte.pickerVisible()) closeEmojiPanel();
            else openEmojiPanelForStatus(insertIntoStatus);
        },
        save: () => { const v = input.value.trim(); close(); saveStatus(v); },
        clear: () => { close(); saveStatus(''); },
        backdrop: () => {
            // First outside tap dismisses the emoji panel (the document delegate
            // handles it); the next one dismisses the dialog.
            if (VectorSvelte.pickerVisible()) return;
            close();
        },
    };

    input.load(strCurrent);
    input.oninput = updatePreview;
    // Enter saves: statuses have no second line to go to.
    input.onkeydown = (e) => {
        if (e.key === 'Enter') {
            e.preventDefault();
            _statusSession?.save();
        }
    };

    dialog.open({ avatarSrc: getProfileAvatarSrc(cProfile), clearHidden: !strCurrent, panelOpen: false });
    updatePreview();
    pushBack('status-dialog', close);
    // The composer sits inside the overlay; it can take focus only once that has rendered.
    VectorSvelte.flushSync();
    if (!platformFeatures.is_mobile) input.focus();
}

/** Publish a status (optimistic local echo, rollback + alert on failure). */
async function saveStatus(strStatus) {
    const cProfile = arrProfiles.find(a => a.mine);
    const oldStatus = cProfile.status.title;
    const oldTags = cProfile.status.emoji_tags;
    cProfile.status.title = strStatus;
    // Optimistic tags: the equipped-pack superset renders any :shortcode:
    // immediately; the backend's profile_update follows with the exact set.
    cProfile.status.emoji_tags = strStatus ? equippedEmojiTags() : [];
    renderCurrentProfile(cProfile);
    // Every row showing me (rosters, DM list) re-derives off the signal.
    VectorSvelte.touchProfile(cProfile.id);
    if (VectorSvelte.paneShown('profile')) renderProfileTab(cProfile);

    const rollback = () => {
        cProfile.status.title = oldStatus;
        cProfile.status.emoji_tags = oldTags;
        renderCurrentProfile(cProfile);
        VectorSvelte.touchProfile(cProfile.id);
        if (VectorSvelte.paneShown('profile')) renderProfileTab(cProfile);
    };

    try {
        const success = await invoke("update_status", { status: strStatus });
        if (!success) {
            rollback();
            await popupConfirm('Status Update Failed!', 'Failed to broadcast status update to the network.', true, '', 'vector_warning.svg');
        }
    } catch (e) {
        rollback();
        await popupConfirm('Status Update Failed!', escapeHtml(String(e)), true, '', 'vector_warning.svg');
    }
}

/**
 * A GUI wrapper to ask the user for a file path.
 */
async function selectFile() {
    const file = await open({
        multiple: false,
        directory: false
        // No filters = allow all file types
    });
    return file || "";
}

/**
 * A GUI wrapper to ask the user for a folder path (desktop only).
 */
async function selectFolder() {
    const folder = await open({
        multiple: false,
        directory: true
    });
    return folder || "";
}

/**
 * Apply the theme visually by hot-swapping theme CSS files
 * @param {string} theme - The theme name, i.e: vector, chatstr
 * @param {string} mode - The theme mode, i.e: light, dark
 */
function applyTheme(theme = 'vector', mode = 'dark') {
  document.body.classList.remove('vector-theme', 'satoshi-theme', 'chatstr-theme', 'gifverse-theme', 'pivx-theme', 'cyberpunk-theme', 'monero-theme', 'void-theme',);
  document.body.classList.add(`${theme}-theme`);
  
  domTheme.href = `/themes/${theme}/${mode}.css`;
  VectorSvelte.setSettingsScreen({ theme });
}

/**
 * Set and save the theme
 * @param {string} theme - The theme name, i.e: vector, chatstr
 * @param {string} mode - The theme mode, i.e: light, dark
 */
async function setTheme(theme = 'vector', mode = 'dark') {
  applyTheme(theme, mode);
  await saveTheme(theme);
  // Swap the pinned theme emoji pack to match the new theme.
  refreshEmojiPacksForTheme();
}

/** Confirm, then erase the local database and keys. */
async function logoutAccount() {
    // Prompt for confirmation
    const fConfirm = await popupConfirm('Going Incognito?', 'Logging out of Vector will fully erase the database, <b>ensure you have a backup of your keys before logging out!</b><br><br>That said, would you like to continue?', false, '', 'vector_warning.svg');
    if (!fConfirm) return;

    // Begin the logout sequence. The backend now returns `Result<(), String>`
    // and refuses while an encryption migration is in flight — surface that
    // refusal as a popup instead of an uncaught rejection.
    try {
        await invoke('logout');
    } catch (e) {
        await popupConfirm('Logout failed', escapeHtml(String(e)), true);
    }
}

/** Resolves the open Your Keys card's caller once the card closes. */
let keysModalDone = null;
/** Answers the "Show Private Keys?" step: true to go on to the keys. */
let keysWarnAnswer = null;

document.addEventListener('DOMContentLoaded', () => {
    VectorSvelte.setScreen('keysModal', { h: {
        copy: (text) => navigator.clipboard.writeText(text),
        close: closeKeysModal,
        transfer: () => { closeKeysModal(); openTransfer(true); },
        proceed: () => { keysWarnAnswer?.(true); keysWarnAnswer = null; },
    } });
}, { once: true });

function closeKeysModal() {
    if (VectorSvelte.keysModal.closing()) return;
    popBack('keys-modal');
    VectorSvelte.keysModal.close();
    // The values leave the page once the card is gone.
    setTimeout(() => {
        if (!VectorSvelte.keysModal.state().active) VectorSvelte.keysModal.patch({ nsec: '', seed: '' });
    }, 200);
    keysModalDone?.();
    keysModalDone = null;
}

/**
 * Show the account's keys. From Settings it first points at Sign in on Another Device, which is
 * what nearly everyone wants. `saving` is the prompt for a new account in a browser that keeps
 * nothing: the keys are the only way back in, so it goes straight to them and closes only on its
 * button. Resolves when the card closes.
 */
async function exportAccount({ saving = false } = {}) {
    if (!saving && !(await confirmShowKeys())) return;
    let keys;
    try {
        // A PIN or password account answers CREDENTIAL_REQUIRED; a biometric one raises the OS prompt.
        try {
            keys = await invoke('export_keys');
        } catch (e) {
            if (String(e) !== 'CREDENTIAL_REQUIRED') throw e;
            const label = fSecurityType === 'password' ? 'password' : 'PIN';
            keys = await withCurrentCredential('Show Private Keys', `Enter your ${label} to show your keys.`,
                (credential) => invoke('export_keys', { credential }));
        }
    } catch (error) {
        closeKeysModal();
        if (String(error).includes('BIOMETRIC_CANCELLED')) return;
        console.error('Export failed:', error);
        await popupConfirm('Export Failed', escapeHtml(error.toString()), true, '', 'vector_warning.svg');
        return;
    }
    if (!keys) {
        closeKeysModal();
        return;
    }
    await new Promise((resolve) => {
        keysModalDone = resolve;
        if (saving) VectorSvelte.keysModal.open({ stage: 'keys', saving, nsec: keys.nsec, seed: keys.seed_phrase || '' });
        else VectorSvelte.keysModal.patch({ stage: 'keys', nsec: keys.nsec, seed: keys.seed_phrase || '' });
    });
}

/** The "Show Private Keys?" step: resolves true to go on, false if the user went elsewhere or closed it. */
function confirmShowKeys() {
    keysModalDone?.();
    return new Promise((resolve) => {
        keysWarnAnswer = resolve;
        keysModalDone = () => resolve(false);
        VectorSvelte.keysModal.open({ stage: 'warn', saving: false, nsec: '', seed: '' });
        pushBack('keys-modal', closeKeysModal);
    });
}

// Privacy Settings - Simple global variables
let fWebPreviewsEnabled = true;
/** Previews and pictures via the user's Magnitude server, not this device. */
let fProxyMediaEnabled = true;
let fStripTrackingEnabled = true;
let fSendTypingIndicators = true;

// Display Settings - Simple global variables
let fDisplayImageTypes = false;
// Emoticon suggestions (`:)` → 🙂, …). Read by the `:` shortcode selector; default on. Loaded
// from the DB in initSettings (runs at boot) so the value is live before Settings is ever opened.
let emoticonSuggestionsEnabled = true;
// Time suggestions ("in 6 hours" → a countdown chip). Read by the composer's time-suggest.js.
let timeSuggestionsEnabled = true;
// OS autocorrect in the chat box. Default on; macOS users who find the system's
// substitutions too eager can switch it off (which is also what mobile keyboards
// key their correction behavior off).
let fAutocorrectEnabled = true;

/** Reflect the Autocorrect setting onto the chat box (the edit flow reuses the
 *  same textarea). Spellcheck underlines are left alone: the setting governs
 *  the OS *rewriting* text, not marking it. */
function applyAutocorrectSetting() {
    domChatMessageInput.setAttribute('autocorrect', fAutocorrectEnabled ? 'on' : 'off');
}

// Send on Enter: Return sends rather than starting a line. On by default with a real keyboard,
// off on a phone, whose Send button is in reach. Per device, as it suits one keyboard and not
// another, so it lives in localStorage.
let fSendOnEnter = null;

/** Send on Enter, resolved once the platform is known (the default depends on it). */
function sendOnEnter() {
    if (fSendOnEnter !== null || !platformFeatures) return !!fSendOnEnter;
    fSendOnEnter = !platformFeatures.is_mobile;
    try {
        const saved = localStorage.getItem('send_on_enter');
        if (saved !== null) fSendOnEnter = saved === 'true';
    } catch (_) { /* storage blocked: the default */ }
    return fSendOnEnter;
}

/** The keyboard's Return key reads as what it does. */
function applySendOnEnterSetting() {
    domChatMessageInput.setAttribute('enterkeyhint', sendOnEnter() ? 'send' : 'enter');
}

// Security Settings - Encryption state
let fEncryptionEnabled = true;
let fSecurityType = 'pin';
let fMigrationInProgress = false;
let fMigrationEncrypting = false;
let fMigrationRekeying = false;
let unlistenMigrationProgress = null;
let unlistenMigrationComplete = null;

/**
 * Get storage information from the backend
 */
async function getStorageInfo() {
    try {
        const storageData = await invoke('get_storage_info');
        return storageData;
    } catch (error) {
        console.error('Failed to get storage info:', error);
        return null;
    }
}

/**
 * Clear storage by deleting all files in the Vector directory
 */
async function clearStorage() {
    if (VectorSvelte.settingsScreen().storage.clearing) return;

    const confirmClear = await popupConfirm(
        'Clear Storage?',
        "Deletes this account's files, plus the cache. This can't be undone.",
        false,
        '',
        'vector_warning.svg'
    );
    
    if (!confirmClear) return;
    
    VectorSvelte.setSettingsScreen({ storage: { clearing: true } });
    try {
        await invoke('clear_storage');
        // Full clear nukes the image cache too; drop the emoji memos so
        // rendered emojis re-download instead of pointing at deleted files
        reloadCachedEmojiImgs();
        return true;
    } catch (error) {
        console.error('Failed to clear storage:', error);
        await popupConfirm('Clear Failed', `Could not clear storage: ${escapeHtml(String(error.message))}`, true, '', 'vector_warning.svg');
        return false;
    } finally {
        VectorSvelte.setSettingsScreen({ storage: { clearing: false } });
    }
}

/**
 * Load the auto-download settings into their globals, migrating pre-split accounts.
 *
 * Before v0.4.1 there was a single "Auto-Download Limit" where "Off" (0 bytes) doubled as the
 * disable switch — which users didn't discover. It's now a toggle + a limit. Migration: a stored
 * limit of 0 (was Off) becomes toggle OFF with the limit reset to the minimum; any positive limit
 * becomes toggle ON keeping that value; a fresh account gets the defaults (on, 10 MB). Runs at
 * boot so the toggle is honored before Settings is ever opened.
 */
async function initAutoDownloadSettings() {
    const enabledRaw = await loadAutoDownloadEnabledRaw();
    const limitRaw = await invoke('get_sql_setting', { key: 'max_auto_download_bytes' });
    const storedLimit = (limitRaw !== null && limitRaw !== undefined) ? parseInt(limitRaw, 10) : null;

    if (enabledRaw === 'true' || enabledRaw === 'false') {
        // Already split.
        AUTO_DOWNLOAD_ENABLED = enabledRaw === 'true';
        MAX_AUTO_DOWNLOAD_BYTES = (storedLimit && storedLimit > 0) ? storedLimit : 10_485_760;
        return;
    }

    // Not yet split → migrate from the legacy single setting.
    if (storedLimit === 0) {
        AUTO_DOWNLOAD_ENABLED = false;
        MAX_AUTO_DOWNLOAD_BYTES = AUTO_DOWNLOAD_MIN_BYTES;
    } else if (storedLimit && storedLimit > 0) {
        AUTO_DOWNLOAD_ENABLED = true;
        MAX_AUTO_DOWNLOAD_BYTES = storedLimit;
    } else {
        AUTO_DOWNLOAD_ENABLED = true;
        MAX_AUTO_DOWNLOAD_BYTES = 10_485_760;
    }
    await saveAutoDownloadEnabled(AUTO_DOWNLOAD_ENABLED);
    await saveMaxAutoDownloadBytes(MAX_AUTO_DOWNLOAD_BYTES);
}

/** Whether this device can compress the videos it sends. */
function videoCompressionOffered() {
    return !!platformFeatures?.video_compression && platformFeatures.os !== 'android';
}

/** Refresh the Storage breakdown and reflect the auto-download and gallery values. */
async function initStorageSection() {
    VectorSvelte.setStorageLoading(true);
    const storageInfo = await getStorageInfo();
    if (storageInfo) VectorSvelte.setStorageDistribution(storageInfo.type_distribution);
    else VectorSvelte.setStorageLoading(false);
    VectorSvelte.setSettingsScreen({ storage: {
        autoDownload: AUTO_DOWNLOAD_ENABLED, limit: MAX_AUTO_DOWNLOAD_BYTES,
        videoQuality: VIDEO_QUALITY, videoShown: videoCompressionOffered(),
    } });

    // Plain files land in a folder other apps read: the native apps only.
    const [keep, plain] = await Promise.all([
        invoke('get_sql_setting', { key: 'keep_media' }).catch(() => null),
        invoke('get_sql_setting', { key: 'keep_unencrypted' }).catch(() => null),
    ]);
    VectorSvelte.setSettingsScreen({ storage: {
        keepShown: true, keepMedia: keep === 'true', plainShown: platformFeatures.os !== 'web', keepUnencrypted: keep === 'true' && plain === 'true',
    } });

    // Show in Gallery is Android only: the backend command is a no-op elsewhere,
    // and Vector Web on a phone is mobile without a gallery to show in.
    if (platformFeatures.os === 'android') {
        let hidden = false;
        try { hidden = await invoke('get_gallery_hidden'); } catch (_) {}
        VectorSvelte.setSettingsScreen({ storage: { galleryShown: true, galleryHidden: !!hidden } });
    }
}

let fMediaPortTracked = false;

/** Where media kept unencrypted lives, as the user's file manager names it. */
function publicFolderName() {
    return platformFeatures.public_folder;
}

/** Old downloads moving into Vector in the background: shown in Storage while it runs. */
function trackMediaPort() {
    if (fMediaPortTracked) return;
    fMediaPortTracked = true;
    listen('media_import_progress', (evt) => {
        const { done, total, plain } = evt.payload;
        VectorSvelte.setSettingsScreen({ storage: { moving: done < total ? `${done.toLocaleString()} of ${total.toLocaleString()}` : '', movingPlain: !!plain } });
    });
}

/** Category-aware confirmation for a storage delete; returns the user's choice. */
async function confirmStorageDelete(cat, sizeText) {
    let body;
    if (cat.key === '/ai_models') {
        body = `This will delete ${sizeText} of downloaded AI models from this device.<br><br>Voice transcription will download a model again when needed.`;
    } else if (cat.key === '/cache') {
        body = `This will delete ${sizeText} of cached avatars, banners and images.<br><br>Vector rebuilds this cache automatically over time.`;
    } else {
        body = `This will delete ${sizeText} of ${cat.noun} from this device.<br><br>You can download them again from their chats later, if they are still available.`;
    }
    return popupConfirm(cat.title, body, false, '', 'vector_warning.svg');
}

// ============================================================================
// Notification Sound Settings
// ============================================================================

const NOTIF_EXPLAINERS = {
    mute: ['Mute Notification Sounds', 'When enabled, Vector will <b>not play any notification sounds</b> for incoming messages.<br><br>You will still receive visual notifications and badges.'],
    everyone: ['Mute @everyone Pings', 'When enabled, <b>@everyone</b> mentions from group admins will <b>not bypass</b> your group mute setting.<br><br>By default, @everyone pings from admins will notify you even if the group is muted.'],
    push: ['Notify When Closed', 'Lets the people you talk to on Vector wake this device with a notification while Vector is closed.<br><br>Their app encrypts each notification for this device alone, so the server that delivers it can\'t read it, and doesn\'t know who it is from or who it is for.<br><br>Messages from other Nostr apps still arrive the next time you open Vector.'],
    privacy: ['Notification Content Privacy', 'Controls how much of a message shows in OS notifications (lock screen, banners).<br><br><b>Show sender and message</b>: full preview.<br><b>Hide message</b>: shows who messaged you, not what.<br><b>Hide sender</b>: shows the message, not who sent it.<br><b>Hide sender and message</b>: a generic "You received a message", revealing nothing.'],
};

const DISPLAY_EXPLAINERS = {
    startMenu: ['Main Menu', '<b>When enabled:</b> your Profile, Chat, Bookmarks, Mini Apps and Settings live in a Main Menu that opens from your row at the bottom of the sidebar, beside pins for the apps, chats and places you use most.<br><br><b>When disabled:</b> they sit down the sidebar as tabs, as before.<br><br>This applies to this device only.'],
    hideRail: ['Hide Community Rail', 'When enabled, the <b>community rail and its pull tab are hidden</b>, and your communities sit in the chat list behind the <b>All</b>, <b>Messages</b>, <b>Communities</b> and <b>Requests</b> filters.<br><br>This applies to this device only.'],
    imageTypes: ['Display Image Types', 'When enabled, images in chat will display a <b>small badge showing the file type</b> (e.g., PNG, GIF, WEBP) in the corner.<br><br>This helps identify image formats at a glance.'],
    chatBg: ['Background Wallpaper', 'This feature enables and disables background images inside of Chats (DMs & Communities).<br><br>Only applies to certain themes.'],
    timeSuggestions: ['Time Suggestions', 'When you type a time to come, like <b>in 6 hours</b> or <b>dec 25 at 8pm</b>, the composer offers to send it as a time everyone sees in their own zone: a live countdown, or the date and time where they are.<br><br>Press <b>Tab</b> or tap the suggestion to use it; keep typing to leave it as written.'],
    emoticons: ['Emoticon Suggestions', 'When enabled, text emoticons suggest the matching emoji as you type:<br><br><b>:)</b> → 🙂&nbsp;&nbsp; <b>:D</b> → 😄&nbsp;&nbsp; <b>:P</b> → 😛&nbsp;&nbsp; <b>:3</b> → 😺<br><br>Turn it off to type emoticons as plain text (e.g. <b>:3</b>) without the emoji selector getting in the way.'],
    autocorrect: ['Autocorrect', 'When enabled, your device corrects typos as you type in the chat box, using your system\'s autocorrect.<br><br>Turn it off if your system keeps "fixing" words you meant to type.'],
    sendOnEnter: ['Send on Enter', 'When enabled, <b>Enter</b> sends your message, and <b>Shift + Enter</b> starts a new line.<br><br>Turn it off to have Enter always start a new line; send with the Send button, or <b>Ctrl + Enter</b> (<b>Cmd + Enter</b> on a Mac).<br><br>On by default on computers and off on phones. This applies to this device only.'],
    floatingPlayer: ['Floating Player', 'When enabled, <b>audio and video keep playing</b> when you leave their chat, in a small player you can move and resize anywhere.<br><br>Runs of voice messages play through, and a video can shrink to sound only.<br><br>Turn it off to stop media when you leave its chat.'],
};

/**
 * DisplayHelpers: the Display section's toggles. Rich Composer lives in localStorage: the
 * composer is built at module scope before the settings load, and it is a per-device choice.
 * @typedef {Object} DisplayHelpers
 * @property {(key: string, on: boolean) => Promise<void>} change  persist and apply one toggle
 * @property {(key: string) => void} explain  the toggle's info popup
 */
const DISPLAY_HANDLERS = {
    change: async (key, on) => {
        switch (key) {
            case 'hideRail':
                ccSetRailHidden(on);
                break;
            case 'startMenu':
                setStartNavMode(on ? 'start' : 'navbar');
                break;
            case 'imageTypes':
                fDisplayImageTypes = on;
                await saveDisplayImageTypes(on);
                break;
            case 'chatBg':
                document.body.classList.toggle('chat-bg-disabled', !on);
                await saveChatBgEnabled(on);
                refreshChatWallpaper();
                break;
            case 'emoticons':
                emoticonSuggestionsEnabled = on;
                await saveEmoticonSuggestions(on);
                break;
            case 'timeSuggestions':
                timeSuggestionsEnabled = on;
                await saveTimeSuggestions(on);
                break;
            case 'autocorrect':
                fAutocorrectEnabled = on;
                applyAutocorrectSetting();
                await saveAutocorrect(on);
                break;
            case 'sendOnEnter':
                fSendOnEnter = on;
                try { localStorage.setItem('send_on_enter', on ? 'true' : 'false'); } catch (_) { /* this session only */ }
                applySendOnEnterSetting();
                break;
            case 'floatingPlayer':
                VectorSvelte.setPopoutEnabled(on);
                await saveFloatingPlayer(on);
                break;
        }
    },
    explain: (key) => popupConfirm(...DISPLAY_EXPLAINERS[key], true),
};

async function initDisplaySettings() {
    fDisplayImageTypes = await loadDisplayImageTypes();
    const chatBg = await loadChatBgEnabled();
    if (!chatBg) document.body.classList.add('chat-bg-disabled');
    emoticonSuggestionsEnabled = await loadEmoticonSuggestions();
    timeSuggestionsEnabled = await loadTimeSuggestions();
    fAutocorrectEnabled = await loadAutocorrect();
    applyAutocorrectSetting();
    applySendOnEnterSetting();
    const floatingPlayer = await loadFloatingPlayer();
    VectorSvelte.setPopoutEnabled(floatingPlayer);
    VectorSvelte.setDisplaySettings({
        hideRail: VectorSvelte.consoleState().railHidden,
        startMenu: VectorSvelte.startMenuState().mode === 'start',
        imageTypes: fDisplayImageTypes,
        chatBg,
        emoticons: emoticonSuggestionsEnabled,
        timeSuggestions: timeSuggestionsEnabled,
        autocorrect: fAutocorrectEnabled,
        sendOnEnter: sendOnEnter(),
        floatingPlayer,
    });
}

// The enum is adjacently tagged: only Custom carries a path on the wire.
function soundWire(sound) {
    return sound.type === 'Custom' ? { type: 'Custom', path: sound.path } : { type: sound.type };
}

/**
 * Mount the Notifications section and load its state. Sound preferences live in the
 * desktop-only settings blob; the @everyone mute and content privacy are per-key
 * settings the backend reads at notify time (values: full | hide_content | hide_sender | hide_all).
 */
const NOTIF_HANDLERS = {
    saveSounds: ({ globalMute, muteEveryone, sound }) =>
        saveNotificationSettings({ global_mute: globalMute, mute_everyone: muteEveryone, sound: soundWire(sound) })
            .catch((e) => console.error('Failed to save notification settings:', e)),
    saveMuteEveryone: (on) => invoke('set_sql_setting', { key: 'notif_mute_everyone', value: on ? 'true' : 'false' }),
    savePrivacy: (value) => invoke('set_sql_setting', { key: 'notif_content_privacy', value }),
    pickCustom: async () => {
        try {
            return await selectCustomNotificationSound();
        } catch (e) {
            if (e === 'FILE_TOO_LARGE') {
                popupConfirm('File Too Large', 'Notification sounds must be under 1MB. Please choose a shorter audio clip.', true);
            } else if (e === 'AUDIO_TOO_LONG') {
                popupConfirm('Audio Too Long', 'Notification sounds must be 10 seconds or less.', true);
            } else if (e !== 'No file selected') {
                console.error('Failed to select custom sound:', e);
            }
            return null;
        }
    },
    preview: (sound) => previewNotificationSound(soundWire(sound)).catch((e) => console.error('Failed to preview sound:', e)),
    explain: (kind) => popupConfirm(...NOTIF_EXPLAINERS[kind], true),
    allowBrowser: () => invoke('request_web_notifications').then(initNotificationSettings),
    // Called inside the tap: iOS only lets a web app subscribe to push while handling one.
    setPush: (on) => {
        VectorSvelte.setNotifPush('busy');
        return invoke(on ? 'push_enable' : 'push_disable')
            .catch((e) => popupConfirm('Notifications', String(e), true))
            .then(initNotificationSettings);
    },
};

async function initNotificationSettings() {
    const sounds = !!platformFeatures.notification_sounds;
    let blob = { global_mute: false, sound: { type: 'Default' }, mute_everyone: false };
    if (sounds) {
        try {
            blob = await loadNotificationSettings();
        } catch (e) {
            console.error('Failed to load notification settings:', e);
        }
    } else {
        try {
            blob.mute_everyone = (await invoke('get_sql_setting', { key: 'notif_mute_everyone' })) === 'true';
        } catch (_) { /* default off */ }
    }
    let privacy = 'full';
    try {
        const val = await invoke('get_sql_setting', { key: 'notif_content_privacy' });
        if (['hide_content', 'hide_sender', 'hide_all'].includes(val)) privacy = val;
    } catch (_) { /* default full */ }
    // A browser build asks the browser itself, which answers once per site.
    const ask = platformFeatures.os === 'web' && (await invoke('web_notifications').catch(() => null)) === 'default';
    // A browser subscribes through its push service; Android through UnifiedPush.
    const pushable = platformFeatures.os === 'web' || platformFeatures.os === 'android';
    const push = pushable ? await invoke('push_status').catch(() => 'unsupported') : 'unsupported';
    VectorSvelte.setNotifSettings({
        sounds,
        ask,
        globalMute: blob.global_mute,
        muteEveryone: blob.mute_everyone,
        sound: { type: blob.sound?.type || 'Default', path: blob.sound?.path || null },
        privacy,
        push,
    });
}

/**
 * Load and render the blocked users list in Privacy settings
 */
function loadBlockedUsersList() {
    VectorSvelte.reloadBlockedUsers();
}

/** Multi-Circuit: every live connection moves to the new mode at once. */
async function setTorMultiCircuit(on) {
    VectorSvelte.setTransportLocked(true);
    try {
        const state = await invoke('tor_set_multi_circuit', { enabled: on });
        VectorSvelte.setTorMulti(state?.multi_circuit);
        if (torRunning()) await loadTorCircuits(true);
    } catch (err) {
        console.error('[Tor] tor_set_multi_circuit failed:', err);
        await loadTorMulti();
    } finally {
        VectorSvelte.setTransportLocked(false);
    }
}

/** The Tor engine: Vector's own, or one already running here, and where one answers. */
async function loadTorEngine() {
    try { VectorSvelte.setTorEngine(await invoke('tor_get_engine')); } catch (_) { /* keeps the default */ }
}

/** Switch engines, or fix the running Tor's port (`port` null finds it). Tor in use reconnects. */
async function chooseTorEngine(external, port) {
    VectorSvelte.setTorEngine({ busy: true });
    VectorSvelte.setTransportLocked(true);
    try {
        VectorSvelte.setTorEngine(await invoke('tor_set_engine', { external, port }));
        forgetTorCircuits();
    } catch (err) {
        showToast(String(err));
        await loadTorEngine();
    } finally {
        VectorSvelte.setTorEngine({ busy: false });
        VectorSvelte.setTransportLocked(false);
    }
}

/** Multi-Circuit's saved mode, which applies whenever Tor is in use. */
async function loadTorMulti() {
    try { VectorSvelte.setTorMulti((await invoke('tor_get_state'))?.multi_circuit); } catch (_) { /* keeps the default */ }
}

/** The Privacy toggles: keep the global the renderers read, then persist. */
async function setPrivacySetting(key, on) {
    switch (key) {
        case 'webPreviews': fWebPreviewsEnabled = on; await saveWebPreviews(on); break;
        case 'stripTracking': fStripTrackingEnabled = on; await saveStripTracking(on); break;
        case 'sendTyping': fSendTypingIndicators = on; await saveSendTypingIndicators(on); break;
        case 'proxyMedia': fProxyMediaEnabled = on; await saveProxyMedia(on); break;
    }
}

/** The account's synced settings, from the local mirror; edits elsewhere stream in after.
 *  A failed read leaves Streamer Mode as the device mirror booted it. */
async function loadSyncedSettings() {
    const settings = await invoke('get_synced_settings').catch(() => null);
    if (!settings) return;
    // Live on this device and just switched accounts: the stream is still running, so this account goes live too.
    if (VectorSvelte.streamerState().on && !settings.streamer?.on) {
        const live = await invoke('set_streamer_mode', { on: true }).catch(() => null);
        applySyncedSettings(live || { ...settings, streamer: { ...settings.streamer, on: true } });
        return;
    }
    applySyncedSettings(settings);
}

/** One settings view, { advanced, players, streamer: { on, seed, notif, hide_wallpapers } }, from a read, a save or another device. */
function applySyncedSettings(view) {
    VectorSvelte.setAdvancedMode(!!view?.advanced);
    if (view) VectorSvelte.setPlayersOn(view.players);
    const seq = VectorSvelte.streamerState().seq;
    VectorSvelte.setStreamer(view?.streamer);
    if (VectorSvelte.streamerState().seq !== seq) streamerChanged();
}

/**
 * StreamerHelpers: the Streamer Mode card and its rows. Mode and notifications are synced
 * settings; consent is a field of our own kind-0, so other people's apps can read it.
 * @typedef {Object} StreamerHelpers
 * @property {(key: string) => void} help
 * @property {(on: boolean) => Promise<void>} setMode         the store then shows what the backend kept
 * @property {(level: string) => Promise<void>} setNotif      none | hide_content | hide_sender | hide_all
 * @property {(hide: boolean) => Promise<void>} setWallpapers
 * @property {() => string} myNpub
 * @property {() => boolean} consent                          whether we allow streams to show us
 * @property {(on: boolean) => Promise<boolean>} setConsent   the value now in effect
 */
const STREAMER_HANDLERS = {
    help: (key) => showSettingsHelp(key),
    setMode: async (on) => {
        try {
            applySyncedSettings(await invoke('set_streamer_mode', { on }));
        } catch (e) {
            showToast(String(e));
        }
    },
    setNotif: async (level) => {
        try {
            applySyncedSettings(await invoke('set_streamer_notif', { level }));
        } catch (e) {
            showToast(String(e));
        }
    },
    setWallpapers: async (hide) => {
        try {
            applySyncedSettings(await invoke('set_streamer_wallpapers', { hide }));
        } catch (e) {
            showToast(String(e));
        }
    },
    myNpub: () => strPubkey,
    consent: () => !!getProfile(strPubkey)?.stream_consent,
    setConsent: async (on) => {
        const mine = getProfile(strPubkey);
        try {
            const now = !!await invoke('set_stream_consent', { on });
            if (mine) {
                mine.stream_consent = now;
                VectorSvelte.touchProfile(mine.id);
            }
            return now;
        } catch (e) {
            showToast(String(e));
            return !!mine?.stream_consent;
        }
    },
};

/** Shown at once, put back if the backend refuses (it waits for the relay copy first). */
async function saveAdvancedMode(on) {
    VectorSvelte.setAdvancedMode(on);
    try {
        VectorSvelte.setAdvancedMode((await invoke('set_advanced_mode', { on })).advanced);
    } catch (e) {
        VectorSvelte.setAdvancedMode(!on);
        showToast(String(e));
    }
}

/** Shown at once, put back if the backend refuses. */
async function saveEmbeddedPlayers(on) {
    VectorSvelte.setPlayersOn(on);
    try {
        applySyncedSettings(await invoke('set_embedded_players', { on }));
    } catch (e) {
        VectorSvelte.setPlayersOn(!on);
        showToast(String(e));
    }
}

/** Copy the pre-fetched logs (clipboard writes must run inside the click). */
function copyLogs() {
    if (!window._cachedLogs) {
        showToast('No logs to copy!');
        return;
    }
    const lines = window._cachedLogs.split('\n').filter(l => l.trim()).length;
    navigator.clipboard.writeText(window._cachedLogs).then(() => {
        showToast('Copied ' + lines + ' log entries to clipboard');
    });
}

/**
 * Initialize settings on app start
 */
async function initSettings() {
    // Load privacy settings from DB (default to true)
    fWebPreviewsEnabled = await loadWebPreviews();
    fStripTrackingEnabled = await loadStripTracking();
    fSendTypingIndicators = await loadSendTypingIndicators();
    fProxyMediaEnabled = await loadProxyMedia();
    VectorSvelte.setSettingsScreen({ privacy: { webPreviews: fWebPreviewsEnabled, stripTracking: fStripTrackingEnabled, sendTyping: fSendTypingIndicators, proxyMedia: fProxyMediaEnabled } });

    // Auto-download toggle + limit (migrates pre-split accounts). At boot so the
    // gate in message-row.js is correct before Settings is opened.
    await initAutoDownloadSettings();
    VIDEO_QUALITY = await loadVideoQuality();
    trackMediaPort();

    // The network in use, and the settings of each network this build has. Signing in changes
    // whose settings they are, so they are read again whatever the view says.
    const net = await fetchTransportView();
    await loadTransportConfig();
    if (net?.supported?.includes('tor')) {
        await loadTorMulti();
        await loadTorEngine();
        await loadTorBridges();
    }

    await initDisplaySettings();

    await initNotificationSettings();

    // Logs are fetched when Settings opens, so Copy writes them inside the click.
    window._cachedLogs = '';

    // Battery and the background service: Android's alone, not a phone's on the web.
    if (platformFeatures.os === 'android') {
        try {
            await initBatterySettings();
        } catch (e) {
            console.error('[Battery] initBatterySettings failed:', e);
        }
    }

    // Initialize encryption settings
    await initEncryptionSettings();
}

// ============================================================================
// Encryption Settings
// ============================================================================

/**
 * Initialize encryption settings UI and event listeners
 */
async function initEncryptionSettings() {
    try {
        const status = await invoke('get_encryption_status', { npub: null });
        fEncryptionEnabled = status.enabled;
        fSecurityType = status.security_type || 'pin';
    } catch (e) {
        console.error('Failed to get encryption status:', e);
        fEncryptionEnabled = true;
    }
    syncSecurityState();

    setupMigrationEventListeners();
    await initUnlockMethodRow();
}

/** Push the flows' globals into the Security reconciler's state. */
function syncSecurityState() {
    VectorSvelte.setSecurity({ enabled: fEncryptionEnabled, type: fSecurityType });
}

/**
 * The one warning biometric-only mode ships with: removing the device's
 * screen lock destroys the hardware key that guards this device's data.
 * Everything else (new fingerprints, changed PIN) is safe and silent.
 */
async function confirmBiometricOnlyWarning() {
    return await popupConfirm(
        'Before you continue',
        'Vector will be protected by your device\'s screen lock: fingerprint, face, or device PIN.<br><br>' +
        '<b>Do not remove your phone\'s screen lock without first disabling Local Encryption in Vector</b>, ' +
        'or this device loses access to its encrypted data and you will need to sign in with your keys again.<br><br>' +
        'Changing your PIN or adding fingerprints is always safe.',
        false, '', 'vector_warning.svg'
    );
}

/** Re-sync the encryption toggle from backend truth after a state-desync refusal. */
async function resyncEncryptionToggle() {
    try {
        const st = await invoke('get_encryption_status', { npub: null });
        fEncryptionEnabled = st.enabled;
        fSecurityType = st.security_type || 'pin';
        syncSecurityState();
    } catch (e) { /* keep last known state */ }
}

/**
 * Enable Local Encryption in biometric-only mode (generated credential,
 * hardware-wrapped). Shared by the Local Encryption toggle's offer and a
 * direct tap on the Biometric Unlock row. Returns true on success.
 */
async function enableBiometricOnlyEncryption() {
    if (!(await confirmBiometricOnlyWarning())) return false;
    // Set BEFORE the invoke: encryption_migration_complete fires from inside
    // the command, and its refresh must read the new type, not the stale one.
    const prevSecurityType = fSecurityType;
    fSecurityType = 'biometric';
    showMigrationModal(true);
    try {
        await invoke('enable_encryption_biometric');
        syncSecurityState();
        return true;
    } catch (e) {
        fSecurityType = prevSecurityType;
        hideMigrationModal();
        const msg = String(e);
        if (msg.includes('already enabled') || msg.includes('already in progress')) {
            await resyncEncryptionToggle();
        } else if (!msg.includes('BIOMETRIC_CANCELLED')) {
            await popupConfirm('Encryption Failed', escapeHtml(msg), true);
        }
        return false;
    }
}

/**
 * Unlock-method row: shows which credential guards this account and switches
 * between the two MUTUALLY EXCLUSIVE modes — OS-backed (biometrics/device
 * credential) or Vector-backed (PIN/password). Never both: one credential
 * means one login path. Switching re-keys the store in memory (the same
 * engine as Change PIN), so plaintext never touches disk.
 */
async function initUnlockMethodRow() {
    let bioSupported = false;
    if (platformFeatures.os === 'android') {
        try {
            const st = await invoke('biometric_status');
            bioSupported = !!st.supported;
        } catch (e) { /* leave unsupported */ }
    }
    VectorSvelte.setSecurity({ enabled: fEncryptionEnabled, type: fSecurityType, bioSupported });
}

/** The Unlock row's button: flip between the two mutually exclusive modes. */
async function switchUnlockMethod() {
    if (fMigrationInProgress) return;
    if (fSecurityType === 'biometric') await switchToCredentialMode();
    else await switchToBiometricMode();
}

/** Vector-backed to OS-backed. The prompt happens before anything commits. */
async function switchToBiometricMode() {
    if (!(await confirmBiometricOnlyWarning())) return;
    const label = fSecurityType === 'password' ? 'Password' : 'PIN';
    let credential;
    try {
        credential = await askCurrentCredential(`Enter Current ${label}`, `Enter your current ${credNoun(label)} to switch to biometric unlock.`);
    } catch (e) {
        await popupConfirm('Could not verify', escapeHtml(String(e)), true);
        return;
    }
    if (!credential) return;
    const prev = fSecurityType;
    fSecurityType = 'biometric';
    fMigrationRekeying = true;
    showMigrationModal(true);
    try {
        await invoke('switch_to_biometric', { credential });
        syncSecurityState();
    } catch (e) {
        fSecurityType = prev;
        fMigrationRekeying = false;
        hideMigrationModal();
        const msg = String(e);
        if (!msg.includes('BIOMETRIC_CANCELLED')) {
            await popupConfirm('Could not switch', escapeHtml(msg), true);
        }
        syncSecurityState();
    }
}

/** OS-backed to Vector-backed. The backend's OS prompt proves the current mode. */
async function switchToCredentialMode() {
    const result = await promptSecurityCredential(
        'Switch to PIN or Password',
        'Choose the credential that will unlock Vector from now on. There is no recovery if you forget it!'
    );
    if (!result) return;
    const prev = fSecurityType;
    fSecurityType = result.securityType;
    fMigrationRekeying = true;
    showMigrationModal(true);
    try {
        await invoke('switch_to_credential', {
            credential: result.credential,
            securityType: result.securityType,
        });
        syncSecurityState();
    } catch (e) {
        fSecurityType = prev;
        fMigrationRekeying = false;
        hideMigrationModal();
        if (!String(e).includes('BIOMETRIC_CANCELLED')) {
            await popupConfirm('Could not switch', escapeHtml(String(e)), true);
        }
        syncSecurityState();
    }
}

/**
 * Handle encryption toggle change
 */
async function handleEncryptionToggleChange(desired) {
    // Block if migration running or a credential modal is already open
    if (fMigrationInProgress || VectorSvelte.credentialState().open) {
        syncSecurityState();
        return;
    }
    if (desired) await handleEnableEncryption();
    else await handleDisableEncryption();
}

/** Enable encryption; any exit before the backend commits snaps the toggle back. */
async function handleEnableEncryption() {
    // Android with capable hardware: offer biometric-only mode first — a
    // generated credential nobody knows, unlocked solely by the OS.
    if (platformFeatures.os === 'android') {
        let bs = null;
        try { bs = await invoke('biometric_status'); } catch (e) {}
        if (bs && bs.supported) {
            const useBio = await popupConfirm(
                'Protect with Biometrics?',
                'Unlock Vector with your fingerprint, face, or device PIN. No Vector PIN to remember.<br><br>Choose Cancel to set a PIN or Password instead.',
                false, '', 'vector-check.svg', '', 'Use Biometrics'
            );
            if (useBio) {
                const ok = await enableBiometricOnlyEncryption();
                if (!ok) syncSecurityState();
                return;
            }
        }
    }

    // Ask user to choose security type
    const result = await promptSecurityCredential('Set Up Encryption', 'Choose how to protect your local data. There is no recovery if you forget!');

    if (!result) {
        syncSecurityState();
        return;
    }

    // Show migration modal and start encryption
    showMigrationModal(true);

    try {
        fSecurityType = result.securityType;
        await invoke('enable_encryption', { credential: result.credential, securityType: result.securityType });
        syncSecurityState();
    } catch (e) {
        hideMigrationModal();
        await popupConfirm(
            'Encryption Failed',
            `Failed to enable encryption: ${escapeHtml(String(e))}`,
            true,
            '',
            'vector_warning.svg'
        );
        syncSecurityState();
    }
}

// ==========================================================================
// Credential Modal API
// ==========================================================================
// A reusable modal matching the migration modal design, with proper PIN row
// and password input. Modes: 'pin', 'password', 'type-select'.

/**
 * Show the credential modal in a specific mode.
 * @param {Object} opts
 * @param {'pin'|'password'|'type-select'} opts.mode - Which input to show
 * @param {string} opts.title - Modal title
 * @param {string} opts.subtitle - Subtitle / description text
 * @param {string} [opts.confirmText='Confirm'] - Text for the action button
 * @param {boolean} [opts.error=false] - The subtitle reports a mistake (wrong or mismatched entry)
 * @returns {Promise<string|null>} - credential string, type string, or null if cancelled
 */
function showCredentialModal({ mode, title, subtitle, confirmText = 'Confirm', error = false }) {
    return new Promise((resolve) => {
        let done = false;
        const finish = (value) => {
            if (done) return;
            done = true;
            popBack('credential');
            VectorSvelte.closeCredentialDialog();
            resolve(value);
        };
        // Back answers the prompt, never the card it was opened over.
        pushBack('credential', () => finish(null));
        VectorSvelte.openCredentialDialog(
            { mode, title, subtitle, subtitleError: error, confirmText: mode === 'type-select' ? (confirmText || 'Continue') : confirmText },
            { cancel: () => finish(null), submit: (value) => finish(value) },
        );
    });
}

/** A credential as it reads mid-sentence: "PIN" keeps its capitals, "password" doesn't. */
const credNoun = (label) => (label === 'PIN' ? 'PIN' : label.toLowerCase());

/**
 * Ask for the current PIN or password until `attempt(credential)` accepts it; the modal holds,
 * controls gone, while Argon2 runs. Resolves to attempt's result, or undefined on cancel.
 */
async function withCurrentCredential(title, subtitle, attempt) {
    const label = fSecurityType === 'password' ? 'Password' : 'PIN';
    let prompt = subtitle;
    let mistake = false;
    while (true) {
        const entered = await showCredentialModal({ mode: fSecurityType, title, subtitle: prompt, error: mistake });
        if (!entered) return undefined;
        mistake = true;
        VectorSvelte.openCredentialDialog(
            { mode: 'validating', title, subtitle: `Checking your ${credNoun(label)}…` },
            { cancel: () => {}, submit: () => {} },
        );
        // Back can't close what's underneath while the check runs.
        let checking = true;
        const hold = () => { if (checking) pushBack('credential', hold); };
        pushBack('credential', hold);
        try {
            return await attempt(entered);
        } catch (e) {
            const locked = String(e).match(/^CREDENTIAL_LOCKED:(\d+)/)?.[1];
            if (locked) {
                const secs = Number(locked);
                prompt = `Too many wrong tries. Try again in ${secs >= 60 ? `${Math.ceil(secs / 60)} min` : `${secs} s`}.`;
                continue;
            }
            if (String(e) !== 'CREDENTIAL_INCORRECT') throw e;
            prompt = `Incorrect ${credNoun(label)}, try again.`;
        } finally {
            checking = false;
            popBack('credential');
            VectorSvelte.closeCredentialDialog();
        }
    }
}

/** The current PIN or password once the backend accepts it, or undefined on cancel. */
function askCurrentCredential(title, subtitle) {
    return withCurrentCredential(title, subtitle, async (credential) => {
        await invoke('verify_credential', { credential });
        return credential;
    });
}

/**
 * Prompt user to choose a security type and enter + confirm a credential.
 * Uses the custom credential modal for all phases.
 * @param {string} title - Overall flow title
 * @param {string} message - Description for the type selection phase
 * @returns {Promise<{credential: string, securityType: string}|null>}
 */
async function promptSecurityCredential(title, message) {
    // Phase 1: Choose security type
    const secType = await showCredentialModal({
        mode: 'type-select',
        title,
        subtitle: message,
        confirmText: 'Continue',
    });
    if (!secType) return null;

    const label = secType === 'pin' ? 'PIN' : 'Password';
    const defaultSubtitle = secType === 'pin' ? 'Enter a 6-digit PIN.' : 'Enter a password (4+ characters).';
    let entrySubtitle = defaultSubtitle;
    let entryError = false;

    // Loop: enter + confirm, retry inline on mismatch or too-short
    while (true) {
        // Phase 2: Enter credential
        const credential = await showCredentialModal({
            mode: secType,
            title: `Create ${label}`,
            subtitle: entrySubtitle,
            error: entryError,
        });
        if (!credential) return null;

        // Password length validation
        if (secType === 'password' && credential.length < 4) {
            entrySubtitle = 'Too short. Use at least 4 characters.';
            entryError = true;
            continue;
        }

        // Phase 3: Confirm credential
        const confirmed = await showCredentialModal({
            mode: secType,
            title: `Confirm ${label}`,
            subtitle: `Re-enter your ${credNoun(label)}.`,
        });
        if (!confirmed) return null;

        if (confirmed !== credential) {
            entrySubtitle = `${label}s didn't match. Try again.`;
            entryError = true;
            continue;
        }

        return { credential, securityType: secType };
    }
}

/**
 * Handle changing PIN/Password (re-keying)
 */
async function handleChangeCredential() {
    if (fMigrationInProgress || VectorSvelte.credentialState().open) return;

    // Step 1: Ask for current credential and verify it
    const currentLabel = fSecurityType === 'password' ? 'Password' : 'PIN';
    let oldCredential;
    try {
        oldCredential = await askCurrentCredential(
            `Enter Current ${currentLabel}`,
            `Please enter your current ${credNoun(currentLabel)} to continue.`,
        );
    } catch (e) {
        await popupConfirm('Could not verify', escapeHtml(String(e)), true, '', 'vector_warning.svg');
        return;
    }
    if (!oldCredential) return;

    // Step 2: Choose new security type + credential
    const result = await promptSecurityCredential(
        `Change ${currentLabel}`,
        `Choose a new security type and credential.`
    );
    if (!result) return;

    // Step 3: Re-key
    fMigrationRekeying = true;
    showMigrationModal(true);

    try {
        await invoke('rekey_encryption', {
            oldCredential,
            newCredential: result.credential,
            securityType: result.securityType,
        });
        fSecurityType = result.securityType;
        syncSecurityState();
    } catch (e) {
        hideMigrationModal();
        fMigrationRekeying = false;
        await popupConfirm(
            'Re-keying Failed',
            `Failed to change credential: ${escapeHtml(String(e))}`,
            true,
            '',
            'vector_warning.svg'
        );
    }
}

/** Disable encryption; a cancel or failure snaps the toggle back. */
async function handleDisableEncryption() {
    // Confirm with user
    const confirmed = await popupConfirm(
        'Disable Encryption?',
        'This will decrypt all your local data and remove PIN protection.<br><br>' +
        '<b>Your messages and keys will be stored in plain text.</b><br><br>' +
        'This is useful for faster app startup on personal devices, but reduces security if your device is lost or stolen.',
        false,
        '',
        'vector_warning.svg'
    );

    if (!confirmed) {
        syncSecurityState();
        return;
    }

    // A biometric account proves itself at the OS prompt the backend raises.
    let credential;
    if (fSecurityType !== 'biometric') {
        const label = fSecurityType === 'password' ? 'Password' : 'PIN';
        try {
            credential = await askCurrentCredential(`Enter ${label}`, `Enter your ${credNoun(label)} to turn off Local Encryption.`);
        } catch (e) {
            await popupConfirm('Could not verify', escapeHtml(String(e)), true, '', 'vector_warning.svg');
        }
        if (!credential) {
            syncSecurityState();
            return;
        }
    }

    // Show migration modal and start decryption
    showMigrationModal(false);

    try {
        await invoke('disable_encryption', { credential });
        // Success - migration complete event will hide modal
    } catch (e) {
        hideMigrationModal();
        if (String(e).includes('BIOMETRIC_CANCELLED')) {
            syncSecurityState();
            return;
        }
        await popupConfirm(
            'Decryption Failed',
            `Failed to disable encryption: ${escapeHtml(String(e))}`,
            true,
            '',
            'vector_warning.svg'
        );
        syncSecurityState();
    }
}

/**
 * Set up Tauri event listeners for migration progress
 */
async function setupMigrationEventListeners() {
    const { listen } = window.__TAURI__.event;

    // Clean up previous listeners to prevent stacking on re-init
    if (unlistenMigrationProgress) { unlistenMigrationProgress(); unlistenMigrationProgress = null; }
    if (unlistenMigrationComplete) { unlistenMigrationComplete(); unlistenMigrationComplete = null; }

    // Listen for migration progress updates
    unlistenMigrationProgress = await listen('encryption_migration_progress', (event) => {
        const { total, completed, phase } = event.payload;
        updateMigrationProgress(total, completed, phase);
    });

    // Listen for migration completion
    unlistenMigrationComplete = await listen('encryption_migration_complete', () => {
        const wasEncrypting = fMigrationEncrypting;
        const wasRekeying = fMigrationRekeying;
        hideMigrationModal();
        fMigrationRekeying = false;
        // A re-key keeps encryption on; otherwise the migration's direction is the new state.
        if (!wasRekeying) fEncryptionEnabled = wasEncrypting;
        syncSecurityState();
        showToast(wasRekeying
            ? (fSecurityType === 'biometric' ? 'Now unlocking with biometrics' : 'Unlock method updated')
            : wasEncrypting ? 'Encryption enabled' : 'Encryption disabled');
    });
}

/**
 * Show the migration progress modal
 * @param {boolean} encrypting - True if encrypting, false if decrypting
 */
function showMigrationModal(encrypting) {
    fMigrationInProgress = true;
    fMigrationEncrypting = encrypting;
    VectorSvelte.showMigration(fMigrationRekeying ? 'Changing Credential' : encrypting ? 'Enabling Encryption' : 'Disabling Encryption');
}

/**
 * Hide the migration progress modal
 */
function hideMigrationModal() {
    fMigrationInProgress = false;
    VectorSvelte.hideMigration();
}

/**
 * Update the migration progress display
 * @param {number} total - Total items to process
 * @param {number} completed - Items completed
 * @param {string} phase - Current phase description
 */
// ============================================================================
// Battery & Background Service Settings (mobile only)
// ============================================================================

/** Reflect the background service and battery exemption into the Battery section. */
async function refreshBatterySection() {
    const enabled = await invoke('get_background_service_enabled');
    const exempt = enabled ? await invoke('check_battery_optimized') : true;
    VectorSvelte.setSettingsScreen({ battery: { shown: true, enabled, warning: enabled && !exempt } });
}

async function initBatterySettings() {
    await refreshBatterySection();
}

/** Tapping the warning opens the system dialog; re-check once the app is back. */
async function batteryWarningTap() {
    await invoke('request_battery_optimization');
    await waitForVisibility();
    const nowExempt = await invoke('check_battery_optimized');
    VectorSvelte.setSettingsScreen({ battery: { warning: !nowExempt } });
}

/** The Run in Background toggle. Turning on needs the battery exemption first. */
async function setBackgroundService(on) {
    if (on) {
        const exempt = await invoke('check_battery_optimized');
        if (!exempt) {
            await invoke('request_battery_optimization');
            await waitForVisibility();
            const nowExempt = await invoke('check_battery_optimized');
            if (!nowExempt) {
                VectorSvelte.setSettingsScreen({ battery: { enabled: false, warning: false } });
                popupConfirm('Battery Optimization', 'Battery optimization must be disabled for reliable background notifications.', true, '', 'vector_warning.svg');
                return;
            }
        }
        await invoke('set_background_service_enabled', { enabled: true });
        VectorSvelte.setSettingsScreen({ battery: { enabled: true, warning: false } });
    } else {
        await invoke('set_background_service_enabled', { enabled: false });
        VectorSvelte.setSettingsScreen({ battery: { enabled: false, warning: false } });
    }
}

/**
 * Once per account after sign-in: offer push. A phone push can't reach is offered the
 * background service instead, and a browser without push its own notifications.
 */
async function offerNotifications() {
    const push = await invoke('push_status').catch(() => 'unsupported');
    if (push === 'off') {
        if (await invoke('get_sql_setting', { key: 'push_prompted' }).catch(() => null)) return;
        // Running in the background already brings their notifications.
        if (platformFeatures.os === 'android' && await invoke('get_background_service_enabled')) return;
        await invoke('set_sql_setting', { key: 'push_prompted', value: 'true' });
        const allow = await popupConfirm('Notifications', 'Get notified of new messages, even while Vector is closed.', false, '', 'vector_bell.svg', '', 'Allow', false, null, 'Not Now');
        // Still inside the tap: iOS only lets a web app subscribe to push while handling one.
        if (allow) await NOTIF_HANDLERS.setPush(true);
        return;
    }
    if (platformFeatures.os === 'web') return invoke('offer_web_notifications');
    if (push === 'unsupported' && !(await invoke('get_background_service_prompted'))) {
        await invoke('set_background_service_prompted');
        await showBackgroundServicePrompt();
    }
}

/** Ask to turn on the background service, for a phone push can't reach. */
async function showBackgroundServicePrompt() {
    const confirmed = await popupConfirm(
        'Background Notifications',
        'Vector can run in the background to deliver <b>instant notifications</b>.<br><br>This requires disabling battery optimization for Vector so Android doesn\'t kill the service.<br><br>You can change this later in Settings.',
        false, '', 'vector_warning.svg'
    );

    if (confirmed) {
        // User chose "Enable" — explicitly persist enabled=true and request battery exemption
        await invoke('set_background_service_enabled', { enabled: true });
        await invoke('request_battery_optimization');
        // Best-effort wait for user to return from system dialog (non-blocking)
        await waitForVisibility();
    } else {
        // User chose "Not Now" — disable the background service
        await invoke('set_background_service_enabled', { enabled: false });
    }

    await refreshBatterySection();
}

/**
 * Returns a promise that resolves when the page becomes visible again
 * after being hidden (e.g. user returns from system settings dialog).
 * If the page never becomes hidden within 1s, resolves immediately
 * (dialog may have been suppressed or instant-dismissed).
 */
function waitForVisibility() {
    return new Promise(resolve => {
        let hidden = document.hidden;
        const handler = () => {
            if (document.hidden) {
                hidden = true;
            } else if (hidden) {
                // Page was hidden and is now visible again
                document.removeEventListener('visibilitychange', handler);
                setTimeout(resolve, 300);
            }
        };
        document.addEventListener('visibilitychange', handler);
        // Timeout: if the dialog never hid us, resolve after 1s
        setTimeout(() => {
            document.removeEventListener('visibilitychange', handler);
            resolve();
        }, 1000);
    });
}

function updateMigrationProgress(total, completed, phase) {
    const percentage = total > 0 ? Math.round((completed / total) * 100) : 0;
    let phaseText = phase;
    if (phase === 'decrypting') {
        phaseText = `Decrypting messages... ${completed.toLocaleString()} / ${total.toLocaleString()}`;
    } else if (phase === 'encrypting') {
        phaseText = `Encrypting messages... ${completed.toLocaleString()} / ${total.toLocaleString()}`;
    } else if (phase === 'rekeying') {
        phaseText = `Re-encrypting messages... ${completed.toLocaleString()} / ${total.toLocaleString()}`;
    } else if (phase === 'finalizing') {
        phaseText = 'Finalizing...';
    }
    VectorSvelte.setMigrationProgress(phaseText, percentage);
}

// Help prompts: one explainer per info icon. A function body resolves at click
// time (the change-PIN wording follows the security type).
const SETTINGS_HELP = {
    clock: ['Decentralised Clock', 'When enabled, Vector keeps time by your Nostr relays instead of this device. It asks up to eight of them for the time every hour, and uses their time only when at least three agree; otherwise it keeps this device’s.<br><br>A device whose clock has drifted otherwise sends messages that look minutes old or from the future, sees others’ messages the same way, and gets turned away by media servers that check the time.<br><br>Off: Vector uses this device’s clock as it is.'],
    keepMedia: ['Keep Files on This Device', '<b>When enabled:</b> every file you receive is kept on this device, encrypted, so it opens instantly and never downloads twice.<br><br><b>When disabled:</b> files stay in memory while Vector is open, and load again after it closes. One too large to hold waits for a tap, then is kept. Turning it off deletes what it kept.'],
    keepUnencrypted: () => ['Keep Unencrypted', `What Vector keeps is saved as normal files in ${publicFolderName()}, so other apps and backups can open them.<br><br>Anyone with access to this device's files can open them too.`],
    stripTracking: ['Strip Tracking Markers', 'When enabled, Vector will <b>automatically remove tracking markers</b> from URLs before displaying or sending them.<br><br>This helps reduce your footprint and enhances your privacy with no loss in functionality, only disable if you know what you\'re doing.'],
    sendTyping: ['Send Typing Indicators', 'When enabled, Vector will <b>notify your contacts when you are typing</b> a message to them.<br><br>Disable this if you prefer to type without others knowing you are composing a message.'],
    proxyMedia: ['Proxy Previews & Media', 'Fetches link previews and every download (avatars, banners, custom emoji, GIFs, pictures posted as links, attachments, wallpapers, community logos, mini apps) through your Magnitude server instead of from this device. Only your Nostr relays and Vector\'s own servers are reached directly.<br><br>A file loaded directly is a request from <b>your</b> address to whoever hosts it; through Magnitude, they see the server instead. Needs a Magnitude server in your Blossom list that offers it.<br><br>On Tor or I2P, a link preview with no Magnitude server to fetch it loads through that network instead.<br><br>Off: everything loads directly from its source.'],
    transport: ['Routing', 'Choose how Vector reaches relays and servers.<br><br><b>Tor</b> and <b>I2P</b> hide your IP address. Calls and multiplayer Mini Apps ask before connecting outside them.'],
    torMultiCircuit: ['Multi-Circuit', 'Each relay and media server gets its own Tor circuit. No single exit sees every server you use, and a slow circuit only slows the one connection riding it.<br><br>Turn this off to send everything over one shared circuit, like a VPN: fewer circuits to build, and one exit for all your traffic.'],
    torExternal: ['Use Running Tor', 'Vector connects through a Tor that\'s already running on this device instead of starting its own: <b>Tor Browser</b> (port 9150), or <b>tor</b> or <b>Orbot</b> (port 9050). It starts instantly and shares that Tor\'s bridges.<br><br>Vector trusts whatever answers on this port. Leave the port empty to find it.'],
    torBridges: ['Use Bridges', 'Bridges are private Tor relays that aren\'t listed publicly, so a network that blocks Tor can\'t block them as easily.<br><br>Turn this on if Tor fails to connect where you are, then paste bridge lines from <b>bridges.torproject.org</b>. You can set them up before switching to Tor.'],
    i2pRouter: ['I2P Router', 'Vector uses the I2P router already running on this device, through its SAM bridge.<br><br>In i2pd, set <b>[sam] enabled = true</b>. In Java I2P, start the <b>SAM application bridge</b>. On Android, turn on <b>SAM</b> in the i2pd app, where it starts off.<br><br>For a router on another machine, forward its SAM port to this one, for example over SSH.<br><br>Vector trusts whatever answers on this port. Other apps that can reach your router can use Vector\'s I2P address.'],
    i2pAuth: ['SAM Password', 'Only needed if your router asks for one.'],
    i2pIdentity: ['New Address', 'Vector gets fresh I2P addresses for this account and reconnects.<br><br>Your relays and other servers see different addresses, both shown under Connection. Servers see the new ones from then on.'],
    i2pOnly: ['I2P-Only', 'Vector reaches only I2P relays and servers, plus the I2P addresses you added.<br><br>Other relays and servers stay unreachable while this is on.'],
    i2pOutproxy: ['Outproxies', 'Relays and servers outside I2P are reached through an outproxy, tried in this order.<br><br>An outproxy sees which servers you use, and everyone using it shares its IP address.<br><br>It can link everything you reach through it.'],
    onionAlias: ['Onion Address', 'A server can also be reachable as a Tor onion service. Vector connects there instead of through a Tor exit.<br><br>Your connection stays encrypted to the server itself.'],
    i2pAlias: ['I2P Address', 'A server can also be reachable inside I2P. Vector connects there instead of through an outproxy.<br><br>Your connection stays encrypted to the server itself.'],
    battery: ['Run in Background', 'When enabled, Vector runs a <b>background service</b> to keep your connection alive and deliver <b>instant notifications</b>.<br><br>This requires disabling Android\'s battery optimization for Vector, otherwise the system may kill the service and delay or prevent notifications.'],
    gallery: () => ['Show in Gallery', `Pictures and videos you Save go straight to ${publicFolderName()} and appear in your gallery.<br><br>Off: Vector asks where to save each file, and hides its folder from the gallery.`],
    autoDownload: ['Auto-Download Media', 'When enabled, Vector automatically downloads incoming photos, videos, voice messages and files (up to the size limit below).<br><br>Turn this off to keep attachments as previews and download them by hand, one at a time.'],
    autoDownloadLimit: ['Auto-Download Limit', 'The largest attachment size Vector will fetch automatically.<br><br>Anything above this waits for you to tap Download. Only applies while Auto-Download Media is on.'],
    videoQuality: ['Video Quality', 'How much Vector shrinks the videos you send. Smaller videos send faster and play smoothly on older phones.<br><br><b>Small</b> fits 540p, <b>Balanced</b> and <b>High</b> fit 720p, all at up to 30 fps. A video that is already small enough is sent as it is.<br><br><b>Original</b> never compresses, and the Compress option no longer shows.'],
    clearStorage: ['Clear Storage', 'Deletes the downloaded and sent files Vector has cached on this device, to free up space.<br><br>Your messages stay. Attachments can be downloaded again later if they are still available from their sender.'],
    encryption: ['Local Encryption', 'Protects your messages and keys if your device is lost or stolen.<br><br>Disabling speeds up app launch but stores data in plain text.', 'vector-check.svg'],
    unlockMethod: ['Unlock Method',
        'Your local data is always encrypted. This chooses what unlocks it:<br><br>'
        + '<b>Biometrics</b> uses your device security (fingerprint, face, or device PIN) with a key held in hardware.<br><br>'
        + '<b>PIN or Password</b> uses a credential you type and remember.', 'vector-check.svg'],
    exportAccount: ['Private Keys', 'Shows your private key and seed phrase. You only need these to back up your account offline or to use it in another Nostr app. To use Vector on another device, use Sign in on Another Device instead.'],
    transfer: ['Sign in on Another Device', 'Bring this account to a phone, computer or browser by scanning a code or typing it in. Both devices check a number together and you approve on this device, so your keys never leave it in a form anyone else can read. This device stays signed in.'],
    changePin: () => fSecurityType === 'password'
        ? ['Change Password', 'Your password encrypts all local data including messages, keys, and secrets stored on your device. Resetting it will re-encrypt everything with your new password.']
        : ['Change PIN', 'Your PIN encrypts all local data including messages, keys, and secrets stored on your device. Resetting it will re-encrypt everything with your new PIN.'],
    streamerMode: ['Streamer Mode', 'Hides the names, pictures and keys of anyone who has not allowed streams, so you can share your screen.'],
    streamConsent: ['Show me on streams', 'Lets people using Streamer Mode show your name and picture on their streams.'],
    streamerWallpapers: ['Hide chat wallpapers', 'Shows a plain background in chats while you stream, since a wallpaper can give away who you are talking to.'],
    streamerNotif: ['While streaming, also hide', 'Hides more of each notification while Streamer Mode is on, on top of Notification Content Privacy.'],
    players: ['Video Players', 'Lets YouTube links play right in the chat, from their Web Preview. Nothing loads from YouTube until you press play, and then YouTube sees your IP address like any visit would.<br><br>Players stay off while you use Tor or I2P, since they load outside them.<br><br>This setting follows your account to your other devices.'],
    advancedMode: ['Advanced Mode', 'Shows extra detail meant for developers, such as <b>Copy ID</b> on communities, channels and messages, so a bot can be set up to work in just one of them.<br><br>This setting follows your account to your other devices.'],
    crashLog: ['Logs', 'Copies error logs and crash details to your clipboard.<br><br>Share with developers when reporting bugs to help diagnose issues.'],
    logout: ['Logout', 'Logout will erase the local database and remove all stored keys. You will lose access to your communities unless you have a backup.'],
    // Rendered against the network in use: off Clearnet, every preview fetch rides it or
    // fails closed, so there is no clearnet leak path.
    webPreviews: async () => {
        let view = null;
        try { view = await invoke('transport_get_state'); } catch (_) { /* default warning */ }
        const label = view && view.kind !== 'clearnet' && view.kind !== 'unknown' ? escapeHtml(view.label || view.kind) : '';
        const lead = 'When enabled, Vector will <b>automatically fetch and display previews</b> for links shared in messages.<br><br>';
        if (label) return ['Web Previews', `${lead}You have <b>${label}</b> on, so preview fetches route through it. Your IP address stays hidden from the linked sites.`];
        const others = (view?.supported || []).filter((k) => k !== 'clearnet').map(transportLabel).join(' or ');
        const hint = others ? `<b>Use ${others}</b> (Privacy, Routing) <b>or a VPN</b>` : '<b>Use a VPN</b>';
        return ['Web Previews', `${lead}This may expose your IP address to the linked sites. ${hint} if that\'s a concern.`];
    },
};

// Footer and attribution links. obfs4 is the realistic anti-censorship transport;
// vanilla bridges are essentially abandoned by The Tor Project.
const SETTINGS_LINKS = {
    torAttribution: 'https://torproject.org',
    i2p: 'https://i2p.net',
    website: 'https://vectorapp.io',
    bridges: 'https://bridges.torproject.org/bridges/en?transport=obfs4',
    donate: 'https://vector-privacy.gitbook.io/vector-privacy/vector-messenger/more/donations',
    gitbook: 'https://docs.vectorapp.io',
    privacy: 'https://vectorapp.io/privacy-policy',
};

async function showSettingsHelp(key) {
    // Tor and I2P explain themselves with the login screen's network card.
    if (key === 'tor' || key === 'i2p') {
        VectorSvelte.openNetInfo(key, (link) => openUrl(SETTINGS_LINKS[link]));
        return;
    }
    const entry = SETTINGS_HELP[key];
    const [title, body, icon] = typeof entry === 'function' ? await entry() : entry;
    popupConfirm(title, body, true, '', icon || '');
}

/** Re-authorize the external signer: a direct Amber intent for NIP-55, the bunker form otherwise. */
async function reauthorizeSigner() {
    const nip07 = platformFeatures?.os === 'web' ? await invoke('get_nip07_status').catch(() => null) : null;
    if (nip07) {
        try {
            await invoke('reauthorize_nip07');
            showToast('Signer re-authorized.');
            refreshRemoteSignerCard();
        } catch (err) {
            popupConfirm(String(err), '', true, '', 'vector_warning.svg');
        }
        return;
    }
    const nip55 = await invoke('get_nip55_status').catch(() => null);
    if (nip55) {
        try {
            await invoke('reauthorize_nip55');
            showToast('Signer re-authorized.');
            refreshRemoteSignerCard();
        } catch (err) {
            popupConfirm(String(err), '', true, '', 'vector_warning.svg');
        }
        return;
    }
    if (typeof window.showBunkerForm === 'function') window.showBunkerForm('reauth');
}

// The Settings screen's helpers. Section owners that come up later (the updater,
// the relay list, voice) register their own bags on the store.
/**
 * @typedef {Object} ClockHelpers
 * @property {(key: string) => void} help
 * @property {(on: boolean) => Promise<void>} setDecentralised
 */

const SETTINGS_HELPERS = {
    help: showSettingsHelp,
    // `path`: `category[/section]`.
    copyLink: (path) => copyPlaceLink('Settings', `settings/${path}`),
    placeMenu: (node, path) => attachLongPressContextMenu(node, (x, y) => showContextMenu({
        x, y, items: [...startPinItems(`settings/${path()}`), ...placeLinkItems('Settings', `settings/${path()}`)],
    })),
    openLink: (key) => openUrl(SETTINGS_LINKS[key]),
    setTheme: async (theme) => {
        await setTheme(theme);
        // The breakdown's slice colours follow the theme.
        initStorageSection();
    },
    setPrivacy: setPrivacySetting,
    /** @type {ClockHelpers} */
    clock: {
        help: showSettingsHelp,
        setDecentralised: async (on) => {
            try { VectorSvelte.setClock(await invoke('set_decentralised_clock', { on })); } catch (e) { showToast(String(e)); }
        },
    },
    transport: TRANSPORT_HANDLERS,
    tor: {
        help: showSettingsHelp,
        openLink: (key) => openUrl(SETTINGS_LINKS[key]),
        loadCircuits: () => loadTorCircuits(false),
        refreshCircuitCount: refreshTorCircuitCount,
        // A new circuit rotates the isolation token AND cycles relay sockets; the
        // bridges flows only refresh the display.
        newCircuit: () => loadTorCircuits(true, true),
        setBridgesEnabled: setTorBridgesEnabled,
        setMultiCircuit: setTorMultiCircuit,
        setEngine: chooseTorEngine,
        findTor: loadTorEngine,
        bridgesInput: onTorBridgesInput,
        applyBridges: applyTorBridges,
    },
    streamer: STREAMER_HANDLERS,
    blocked: {
        load: () => invoke('get_blocked_users'),
        getProfile: (npub) => getProfile(npub),
        getName: (x) => getName(x),
        streamHidden: (x) => streamHidden(x),
        getProfileAvatarSrc: (p) => getProfileAvatarSrc(p),
        confirmUnblock: (p) => popupConfirm('Unblock User', `Are you sure you want to unblock ${escapeHtml(getName(p))}?`),
        unblock: async (npub) => {
            await invoke('unblock_user', { npub });
            showToast('User unblocked');
            profileChanged(npub);
        },
        reload: () => VectorSvelte.reloadBlockedUsers(),
    },
    display: DISPLAY_HANDLERS,
    notif: NOTIF_HANDLERS,
    storageDonut: {
        // misc.js loads after this file: resolve at call time.
        formatBytes: (n, decimals) => formatBytes(n, decimals),
        confirmDelete: confirmStorageDelete,
        deleteCategory: async (category, exts) => {
            const result = await invoke('clear_storage_category', { category, exts });
            // The voice settings and dictation read which models are downloaded from this list.
            if (category === 'ai' && platformFeatures.transcription) await window.voiceSettings.loadWhisperModels();
            return result;
        },
        refresh: () => initStorageSection(),
        // The emoji memos and any rendered <img>s point at the deleted cache files
        onCacheCleared: () => reloadCachedEmojiImgs(),
        toast: (msg) => showToast(msg),
        deleteFailed: (e) => popupConfirm('Delete Failed', `Could not delete: ${escapeHtml(String(e))}`, true, '', 'vector_warning.svg'),
    },
    setGalleryHidden: async (hidden) => {
        VectorSvelte.setSettingsScreen({ storage: { galleryHidden: hidden } });
        try {
            await invoke('set_gallery_hidden', { hidden });
        } catch (err) {
            console.error('set_gallery_hidden failed:', err);
        }
    },
    setAutoDownload: async (on) => {
        AUTO_DOWNLOAD_ENABLED = on;
        await saveAutoDownloadEnabled(on);
    },
    setKeepMedia: async (on) => {
        // The toggle moves at once and goes back if the change doesn't happen.
        VectorSvelte.setSettingsScreen({ storage: { keepMedia: on } });
        const undo = () => VectorSvelte.setSettingsScreen({ storage: { keepMedia: !on } });
        if (!on) {
            const kept = await invoke('kept_media_summary').catch(() => ({ files: 0, bytes: 0, busy: false }));
            if (kept.busy) {
                undo();
                return popupConfirm('Downloads in progress', 'Turn this off once your downloads finish.', true, '', 'vector_warning.svg');
            }
            const files = `${kept.files} kept ${kept.files === 1 ? 'file' : 'files'} (${formatBytes(kept.bytes)})`;
            if (kept.files > 0 && !(await popupConfirm('Stop keeping files?', `${files} will be deleted from this device. They load again when you open them.`, false, '', 'vector_warning.svg'))) {
                return undo();
            }
        }
        try {
            await invoke('set_keep_media', { on });
        } catch (e) {
            undo();
            return popupConfirm('Keep Files', String(e), true, '', 'vector_warning.svg');
        }
        if (!on) {
            VectorSvelte.setSettingsScreen({ storage: { keepUnencrypted: false } });
            const info = await getStorageInfo();
            if (info) VectorSvelte.setStorageDistribution(info.type_distribution);
        }
    },
    setKeepUnencrypted: async (on) => {
        VectorSvelte.setSettingsScreen({ storage: { keepUnencrypted: on } });
        const undo = () => VectorSvelte.setSettingsScreen({ storage: { keepUnencrypted: !on } });
        if (on) {
            const st = VectorSvelte.settingsScreen().storage;
            const gallery = st.galleryShown && !st.galleryHidden ? ', and they show in your gallery' : '';
            const body = `Everything Vector keeps becomes a normal file in ${publicFolderName()}. Any app or person with access to this device's files can open them${gallery}.`;
            if (!(await popupConfirm('Keep media unencrypted?', body, false, '', 'vector_warning.svg'))) return undo();
        }
        try {
            await invoke('set_keep_unencrypted', { on });
        } catch (e) {
            undo();
            return popupConfirm('Keep Unencrypted', String(e), true, '', 'vector_warning.svg');
        }
    },
    setVideoQuality: async (quality) => {
        VIDEO_QUALITY = quality;
        VectorSvelte.setSettingsScreen({ storage: { videoQuality: quality } });
        await saveVideoQuality(quality);
    },
    setAutoDownloadLimit: async (bytes) => {
        MAX_AUTO_DOWNLOAD_BYTES = bytes;
        VectorSvelte.setSettingsScreen({ storage: { limit: bytes } });
        await saveMaxAutoDownloadBytes(bytes);
    },
    clearStorage: async () => {
        if (await clearStorage()) initStorageSection();
    },
    setBackgroundService,
    batteryWarningTap,
    security: {
        toggleEncryption: handleEncryptionToggleChange,
        changeCredential: handleChangeCredential,
        switchUnlock: switchUnlockMethod,
        reauthorize: reauthorizeSigner,
        exportAccount,
        transfer: () => openTransfer(true),
        help: showSettingsHelp,
    },
    setAdvancedMode: saveAdvancedMode,
    setPlayers: saveEmbeddedPlayers,
    copyLogs,
    logout: logoutAccount,
};

// Mounted once every script is in: the sections call helpers from files that load later.
document.addEventListener('DOMContentLoaded', () => {
    VectorSvelte.setScreen('settings', { h: SETTINGS_HELPERS });
}, { once: true });
