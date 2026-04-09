export default {
  engine: { start: 'Start', stop: 'Stop', starting: 'Starting…', running: 'Running', stopping: 'Stopping', stopped: 'Stopped' },
  audio: { source: 'Audio Source', system: 'System Output', mic: 'Microphone' },
  lang: { source: 'Recognition Language', target: 'Translation Target', auto: 'Auto Detect', none: 'No Translation' },
  caption: { log: 'Caption Log', clear: 'Clear', exportSrt: 'Export SRT', exportJson: 'Export JSON', preparing: 'Preparing caption window…', waiting: 'Listening for speech…', hideWindow: 'Hide caption window', openSettings: 'Open settings window', clickThrough: 'Click-through - clicks pass through to windows below', cancelClickThrough: 'Cancel click-through - window becomes clickable', alwaysOnTop: 'Always show on top', cancelAlwaysOnTop: 'Cancel always on top' },
  style: { editor: 'Caption Style', preview: 'Live Preview', presets: 'Presets', text: 'Text', bg: 'Background', window: 'Window', save: 'Save', reset: 'Reset to Default' },
  settings: { general: 'General', advanced: 'Advanced', apiKey: 'API Key', apiKeySet: '● Configured', apiKeyUnset: '○ Not configured', apiKeyEdit: 'Edit', apiKeyClear: 'Clear', uiLang: 'UI Language', chunkMs: 'Chunk Size (ms)', vad: 'Client-side VAD', macBackend: 'macOS Audio Backend', sckit: 'ScreenCaptureKit', blackhole: 'BlackHole (experimental)', invalidKeyFormat: 'Invalid key format. DashScope API keys start with "sk-"' },
  nav: { control: 'Control', log: 'Log', style: 'Style', general: 'General', advanced: 'Advanced', debug: 'Debug' },
  error: { noKey: 'Configure your API Key in General Settings first.', sckit: 'Screen Recording permission not granted. Go to System Settings -> Privacy & Security -> Screen Recording, or switch to BlackHole backend.' },
  screenRecording: { denied: 'Screen Recording permission is missing. Request it again below; if you just enabled EchoLens in System Settings, return here and the app will re-check automatically.', restartRequired: 'Screen Recording permission is granted, but macOS requires EchoLens to restart before system audio capture can work in this process.', request: 'Request Access', restart: 'Restart Now', refresh: 'Refresh' },
  mic: { permissionDenied: 'Microphone permission denied. Please allow EchoLens to access microphone in System Settings.' },
  windows: { systemAudioNotSupported: 'System Output audio capture is not supported on Windows. Use a virtual audio cable (e.g., VB-Cable) and select Microphone instead.' },
  debug: { title: 'Debug Log', clear: 'Clear', copyAll: 'Copy All', all: 'All' },
}
