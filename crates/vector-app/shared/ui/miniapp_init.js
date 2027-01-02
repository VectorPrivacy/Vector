
// Mini App initialization script
// This runs in all frames to ensure security

// ============================================================================
// WebGL ANGLE performance shims (Windows)
//
// Every WebGL call that *reads* state back from the GPU forces a synchronous
// pipeline flush through ANGLE's OpenGL→D3D11 translation layer.  On macOS
// (Metal) and Linux (native GL) these round-trips are cheap; on Windows/ANGLE
// they are devastating — a single getError() per draw call drops a 60fps game
// to ~3fps.
//
// Strategy:
//   • getError()              → stub to NO_ERROR (0)
//   • getParameter()          → cache by GLenum (caps/limits never change)
//   • getUniformLocation()    → cache by (program, name) — stable after link
//   • getAttribLocation()     → cache by (program, name) — stable after link
//   • getSupportedExtensions()→ cache once per context
//   • getExtension()          → cache by name
//   • getShaderPrecisionFormat() → cache by (shaderType, precisionType)
// ============================================================================
(function() {
    var NO_ERROR = 0;

    function shimProto(proto) {
        // --- getError: always NO_ERROR ---
        proto.getError = function() { return NO_ERROR; };

        // --- getParameter: cache by GLenum ---
        var realGetParam = proto.getParameter;
        proto.getParameter = function(pname) {
            var c = this.__gpC || (this.__gpC = {});
            if (pname in c) return c[pname];
            return (c[pname] = realGetParam.call(this, pname));
        };

        // --- getUniformLocation: cache by (program, name) ---
        // Result never changes after program linking.  Uses a numeric ID stamped
        // on the program object as map key since WebGLProgram is opaque.
        var realGetUniLoc = proto.getUniformLocation;
        var progId = 0;
        proto.getUniformLocation = function(program, name) {
            if (!program) return realGetUniLoc.call(this, program, name);
            var id = program.__pid;
            if (id === undefined) { id = program.__pid = ++progId; }
            var c = this.__ulC || (this.__ulC = {});
            var key = id + '/' + name;
            if (key in c) return c[key];
            return (c[key] = realGetUniLoc.call(this, program, name));
        };

        // --- getAttribLocation: cache by (program, name) ---
        var realGetAttrLoc = proto.getAttribLocation;
        proto.getAttribLocation = function(program, name) {
            if (!program) return realGetAttrLoc.call(this, program, name);
            var id = program.__pid;
            if (id === undefined) { id = program.__pid = ++progId; }
            var c = this.__alC || (this.__alC = {});
            var key = id + '/' + name;
            if (key in c) return c[key];
            return (c[key] = realGetAttrLoc.call(this, program, name));
        };

        // --- getSupportedExtensions: cache once ---
        var realGetSupExt = proto.getSupportedExtensions;
        proto.getSupportedExtensions = function() {
            var c = this.__seC;
            if (c !== undefined) return c;
            return (this.__seC = realGetSupExt.call(this));
        };

        // --- getExtension: cache by name ---
        var realGetExt = proto.getExtension;
        proto.getExtension = function(name) {
            var c = this.__exC || (this.__exC = {});
            if (name in c) return c[name];
            return (c[name] = realGetExt.call(this, name));
        };

        // --- getShaderPrecisionFormat: cache by (shaderType, precisionType) ---
        var realGetSPF = proto.getShaderPrecisionFormat;
        proto.getShaderPrecisionFormat = function(shaderType, precisionType) {
            var c = this.__spfC || (this.__spfC = {});
            var key = shaderType + '/' + precisionType;
            if (key in c) return c[key];
            return (c[key] = realGetSPF.call(this, shaderType, precisionType));
        };
    }

    try {
        if (typeof WebGLRenderingContext !== 'undefined') {
            shimProto(WebGLRenderingContext.prototype);
        }
        if (typeof WebGL2RenderingContext !== 'undefined') {
            shimProto(WebGL2RenderingContext.prototype);
        }
    } catch (e) {}
})();

// No peer connections: one would reveal the device's IP, and the CSP's `webrtc 'block'`
// isn't enforced by any engine yet.
['RTCPeerConnection', 'webkitRTCPeerConnection'].forEach(function (name) {
    try { window[name] = function () { throw new TypeError(name + ' is not available in Mini Apps'); }; } catch (e) {}
});

// Secure-context APIs a Mini App has no use for (a loopback-hosted app is a
// secure context): local file pickers, WebAuthn and the engine's own
// notification prompt. Best effort; the Permissions-Policy denies WebAuthn too.
try {
    ['showOpenFilePicker', 'showSaveFilePicker', 'showDirectoryPicker'].forEach(function (name) {
        try { Object.defineProperty(window, name, { value: undefined, configurable: false }); } catch (e) {}
    });
    if ('credentials' in navigator) {
        Object.defineProperty(Navigator.prototype, 'credentials', { get: function () { return undefined; }, configurable: false });
    }
    if (window.Notification) {
        Object.defineProperty(Notification, 'requestPermission', { value: function () { return Promise.resolve('denied'); }, configurable: false });
    }
} catch (e) {}

// ============================================================================
// Media API Permission Guards
// WebKit/WKWebView ignores Permissions-Policy headers, so we must enforce
// permissions at the JavaScript level by wrapping getUserMedia/getDisplayMedia
// ============================================================================
(function() {
    'use strict';

    // Store original APIs before any app code can access them
    const originalGetUserMedia = navigator.mediaDevices?.getUserMedia?.bind(navigator.mediaDevices);
    const originalGetDisplayMedia = navigator.mediaDevices?.getDisplayMedia?.bind(navigator.mediaDevices);
    const originalEnumerateDevices = navigator.mediaDevices?.enumerateDevices?.bind(navigator.mediaDevices);
    const originalGeolocation = navigator.geolocation;
    const originalGetCurrentPosition = navigator.geolocation?.getCurrentPosition?.bind(navigator.geolocation);
    const originalWatchPosition = navigator.geolocation?.watchPosition?.bind(navigator.geolocation);
    const originalClipboardReadText = navigator.clipboard?.readText?.bind(navigator.clipboard);
    const originalClipboardWriteText = navigator.clipboard?.writeText?.bind(navigator.clipboard);
    const originalClipboardRead = navigator.clipboard?.read?.bind(navigator.clipboard);
    const originalClipboardWrite = navigator.clipboard?.write?.bind(navigator.clipboard);

    // Permission cache to avoid repeated Tauri calls
    let permissionCache = null;
    let permissionCacheTime = 0;
    const CACHE_TTL = 5000; // 5 seconds

    // Helper to check permission via Tauri
    async function checkPermission(permissionName) {
        // Wait for Tauri to be ready
        const waitForTauri = () => new Promise((resolve) => {
            const check = () => {
                if (window.__TAURI__?.core?.invoke) {
                    resolve();
                } else {
                    setTimeout(check, 10);
                }
            };
            check();
        });

        await waitForTauri();

        // Use cached permissions if fresh
        const now = Date.now();
        if (permissionCache && (now - permissionCacheTime) < CACHE_TTL) {
            return permissionCache.includes(permissionName);
        }

        try {
            // Get granted permissions from backend
            const granted = await window.__TAURI__.core.invoke('miniapp_call', { call: { op: 'granted_permissions' } });
            permissionCache = granted ? granted.split(',').map(p => p.trim()) : [];
            permissionCacheTime = now;
            return permissionCache.includes(permissionName);
        } catch (e) {
            console.warn('[MiniApp] Failed to check permission:', e);
            return false;
        }
    }

    // Create a NotAllowedError like browsers do
    function createNotAllowedError(message) {
        const error = new DOMException(message, 'NotAllowedError');
        return error;
    }

    // Wrap getUserMedia
    if (navigator.mediaDevices && originalGetUserMedia) {
        navigator.mediaDevices.getUserMedia = async function(constraints) {
            const needsMic = constraints?.audio;
            const needsCam = constraints?.video;

            if (needsMic) {
                const allowed = await checkPermission('microphone');
                if (!allowed) {
                    console.warn('[MiniApp] Microphone access denied - permission not granted');
                    throw createNotAllowedError('Microphone permission denied by Vector');
                }
            }

            if (needsCam) {
                const allowed = await checkPermission('camera');
                if (!allowed) {
                    console.warn('[MiniApp] Camera access denied - permission not granted');
                    throw createNotAllowedError('Camera permission denied by Vector');
                }
            }

            // Permission granted, call original
            return originalGetUserMedia(constraints);
        };
    }

    // Wrap getDisplayMedia
    if (navigator.mediaDevices && originalGetDisplayMedia) {
        navigator.mediaDevices.getDisplayMedia = async function(constraints) {
            const allowed = await checkPermission('display-capture');
            if (!allowed) {
                console.warn('[MiniApp] Screen capture denied - permission not granted');
                throw createNotAllowedError('Screen capture permission denied by Vector');
            }
            return originalGetDisplayMedia(constraints);
        };
    }

    // Wrap enumerateDevices to hide devices when no permission
    if (navigator.mediaDevices && originalEnumerateDevices) {
        navigator.mediaDevices.enumerateDevices = async function() {
            const devices = await originalEnumerateDevices();
            const hasMic = await checkPermission('microphone');
            const hasCam = await checkPermission('camera');
            const hasSpeaker = await checkPermission('speaker-selection');

            // Filter devices based on permissions
            return devices.filter(device => {
                if (device.kind === 'audioinput' && !hasMic) return false;
                if (device.kind === 'videoinput' && !hasCam) return false;
                if (device.kind === 'audiooutput' && !hasSpeaker) return false;
                return true;
            }).map(device => {
                // If permission not granted, hide device labels (like browsers do)
                const hasPermission =
                    (device.kind === 'audioinput' && hasMic) ||
                    (device.kind === 'videoinput' && hasCam) ||
                    (device.kind === 'audiooutput' && hasSpeaker);

                if (!hasPermission) {
                    return {
                        deviceId: device.deviceId,
                        kind: device.kind,
                        label: '',
                        groupId: device.groupId
                    };
                }
                return device;
            });
        };
    }

    // Wrap Geolocation API
    if (originalGeolocation && originalGetCurrentPosition) {
        navigator.geolocation.getCurrentPosition = async function(success, error, options) {
            const allowed = await checkPermission('geolocation');
            if (!allowed) {
                console.warn('[MiniApp] Geolocation denied - permission not granted');
                if (error) {
                    error({ code: 1, message: 'Geolocation permission denied by Vector', PERMISSION_DENIED: 1 });
                }
                return;
            }
            return originalGetCurrentPosition(success, error, options);
        };

        navigator.geolocation.watchPosition = async function(success, error, options) {
            const allowed = await checkPermission('geolocation');
            if (!allowed) {
                console.warn('[MiniApp] Geolocation watch denied - permission not granted');
                if (error) {
                    error({ code: 1, message: 'Geolocation permission denied by Vector', PERMISSION_DENIED: 1 });
                }
                return 0;
            }
            return originalWatchPosition(success, error, options);
        };
    }

    // Wrap Clipboard API (both text and binary methods)
    if (navigator.clipboard) {
        if (originalClipboardReadText) {
            navigator.clipboard.readText = async function() {
                const allowed = await checkPermission('clipboard-read');
                if (!allowed) {
                    console.warn('[MiniApp] Clipboard read denied - permission not granted');
                    throw createNotAllowedError('Clipboard read permission denied by Vector');
                }
                return originalClipboardReadText();
            };
        }

        if (originalClipboardWriteText) {
            navigator.clipboard.writeText = async function(text) {
                const allowed = await checkPermission('clipboard-write');
                if (!allowed) {
                    console.warn('[MiniApp] Clipboard write denied - permission not granted');
                    throw createNotAllowedError('Clipboard write permission denied by Vector');
                }
                return originalClipboardWriteText(text);
            };
        }

        // Binary clipboard methods (read/write ClipboardItem objects)
        if (originalClipboardRead) {
            navigator.clipboard.read = async function() {
                const allowed = await checkPermission('clipboard-read');
                if (!allowed) {
                    console.warn('[MiniApp] Clipboard read denied - permission not granted');
                    throw createNotAllowedError('Clipboard read permission denied by Vector');
                }
                return originalClipboardRead();
            };
        }

        if (originalClipboardWrite) {
            navigator.clipboard.write = async function(data) {
                const allowed = await checkPermission('clipboard-write');
                if (!allowed) {
                    console.warn('[MiniApp] Clipboard write denied - permission not granted');
                    throw createNotAllowedError('Clipboard write permission denied by Vector');
                }
                return originalClipboardWrite(data);
            };
        }
    }

    // Wrap Bluetooth API
    if (navigator.bluetooth) {
        const originalRequestDevice = navigator.bluetooth.requestDevice?.bind(navigator.bluetooth);
        if (originalRequestDevice) {
            navigator.bluetooth.requestDevice = async function(options) {
                const allowed = await checkPermission('bluetooth');
                if (!allowed) {
                    console.warn('[MiniApp] Bluetooth denied - permission not granted');
                    throw createNotAllowedError('Bluetooth permission denied by Vector');
                }
                return originalRequestDevice(options);
            };
        }
    }

    // Wrap MIDI API
    if (navigator.requestMIDIAccess) {
        const originalRequestMIDI = navigator.requestMIDIAccess.bind(navigator);
        navigator.requestMIDIAccess = async function(options) {
            const allowed = await checkPermission('midi');
            if (!allowed) {
                console.warn('[MiniApp] MIDI access denied - permission not granted');
                throw createNotAllowedError('MIDI permission denied by Vector');
            }
            return originalRequestMIDI(options);
        };
    }

    // Wrap Screen Wake Lock API
    if (navigator.wakeLock) {
        const originalWakeLockRequest = navigator.wakeLock.request?.bind(navigator.wakeLock);
        if (originalWakeLockRequest) {
            navigator.wakeLock.request = async function(type) {
                const allowed = await checkPermission('screen-wake-lock');
                if (!allowed) {
                    console.warn('[MiniApp] Wake lock denied - permission not granted');
                    throw createNotAllowedError('Screen wake lock permission denied by Vector');
                }
                return originalWakeLockRequest(type);
            };
        }
    }

    // Wrap navigator.permissions.query() to return Vector's permission state
    // Many apps check this before calling getUserMedia, so we need to reflect our state
    if (navigator.permissions && navigator.permissions.query) {
        const originalQuery = navigator.permissions.query.bind(navigator.permissions);
        navigator.permissions.query = async function(descriptor) {
            const name = descriptor?.name;

            // Map permission names to our Vector permission names
            const permissionMap = {
                'microphone': 'microphone',
                'camera': 'camera',
                'geolocation': 'geolocation',
                'clipboard-read': 'clipboard-read',
                'clipboard-write': 'clipboard-write',
                'midi': 'midi',
                'screen-wake-lock': 'screen-wake-lock',
                'display-capture': 'display-capture',
                'speaker-selection': 'speaker-selection',
                'accelerometer': 'accelerometer',
                'gyroscope': 'gyroscope',
                'magnetometer': 'magnetometer',
                'ambient-light-sensor': 'ambient-light-sensor',
                'bluetooth': 'bluetooth',
            };

            const vectorPermission = permissionMap[name];
            if (vectorPermission) {
                const allowed = await checkPermission(vectorPermission);
                // Return a PermissionStatus-like object
                // We return 'granted' if allowed, 'prompt' if not (to encourage the app to try)
                // Using 'prompt' instead of 'denied' lets apps attempt the action and get our proper error
                const state = allowed ? 'granted' : 'prompt';
                return {
                    state: state,
                    name: name,
                    onchange: null,
                    addEventListener: () => {},
                    removeEventListener: () => {},
                    dispatchEvent: () => false,
                };
            }

            // For unknown permissions, fall through to original
            return originalQuery(descriptor);
        };
    }

})();

// Wrap Tauri's __TAURI__ API to restrict access to only allowed commands
// Uses property interception to ensure ZERO timing window for bypass
(function() {
    'use strict';

    const allowedCommands = ['miniapp_call'];

    function wrapTauriApi(tauriObj) {
        if (!tauriObj || !tauriObj.core) return tauriObj;

        const originalCore = tauriObj.core;
        const originalInvoke = originalCore.invoke;

        // Build a plain wrapper object — avoids Proxy invariant violations
        // on frozen/non-configurable properties
        const wrappedCore = {};
        for (const key of Object.getOwnPropertyNames(originalCore)) {
            if (key === 'invoke') continue;
            try {
                Object.defineProperty(wrappedCore, key, {
                    get() { return originalCore[key]; },
                    configurable: true,
                    enumerable: true
                });
            } catch(_) {
                wrappedCore[key] = originalCore[key];
            }
        }
        // Copy prototype methods (Channel, etc.)
        const proto = Object.getPrototypeOf(originalCore);
        if (proto && proto !== Object.prototype) {
            for (const key of Object.getOwnPropertyNames(proto)) {
                if (key === 'constructor' || key === 'invoke' || key in wrappedCore) continue;
                try {
                    Object.defineProperty(wrappedCore, key, {
                        get() { return originalCore[key]; },
                        configurable: true,
                        enumerable: true
                    });
                } catch(_) {}
            }
        }

        // The MCP debug bridge's own commands pass only in a debug build that has it; release
        // also grants them no capability.
        const debugBridge = __VECTOR_DEBUG_BRIDGE__;
        wrappedCore.invoke = async (cmd, args) => {
            if (allowedCommands.includes(cmd) || (debugBridge && cmd.startsWith('plugin:mcp-bridge|'))) {
                return originalInvoke.call(originalCore, cmd, args);
            }
            console.warn('Mini App tried to invoke blocked Tauri command:', cmd);
            throw new Error('Tauri command not available in Mini Apps: ' + cmd);
        };

        // Build a plain wrapper for the top-level __TAURI__ object
        const wrapped = {};
        for (const key of Object.getOwnPropertyNames(tauriObj)) {
            if (key === 'core') continue;
            try {
                Object.defineProperty(wrapped, key, {
                    get() { return tauriObj[key]; },
                    configurable: true,
                    enumerable: true
                });
            } catch(_) {
                wrapped[key] = tauriObj[key];
            }
        }
        wrapped.core = wrappedCore;

        return wrapped;
    }

    // Intercept any assignment to __TAURI__ (zero timing window)
    let _tauriValue = window.__TAURI__ ? wrapTauriApi(window.__TAURI__) : undefined;
    Object.defineProperty(window, '__TAURI__', {
        get() {
            return _tauriValue;
        },
        set(newValue) {
            _tauriValue = wrapTauriApi(newValue);
        },
        configurable: false,  // Prevent re-definition
        enumerable: true
    });
})();
