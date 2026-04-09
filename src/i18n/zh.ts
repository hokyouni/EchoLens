export default {
  engine: { start: '启动', stop: '停止', starting: '启动中…', running: '运行中', stopping: '停止中', stopped: '未启动' },
  audio: { source: '音频来源', system: '系统输出', mic: '麦克风输入' },
  lang: { source: '识别语言', target: '翻译目标', auto: '自动检测', none: '不翻译' },
  caption: { log: '字幕记录', clear: '清空', exportSrt: '导出 SRT', exportJson: '导出 JSON', preparing: '正在启动字幕窗口…', waiting: '正在监听语音输入…', hideWindow: '隐藏字幕窗口', openSettings: '打开设置窗口', clickThrough: '鼠标穿透 - 点击会穿透到下层窗口', cancelClickThrough: '取消鼠标穿透 - 可以点击字幕窗口', alwaysOnTop: '始终显示在最前面', cancelAlwaysOnTop: '取消置顶' },
  style: { editor: '字幕样式', preview: '实时预览', presets: '预设', text: '文字', bg: '背景', window: '窗口', save: '保存', reset: '恢复默认' },
  settings: { general: '通用设置', advanced: '高级设置', apiKey: 'API Key', apiKeySet: '● 已配置', apiKeyUnset: '○ 未配置', apiKeyEdit: '修改', apiKeyClear: '清除', uiLang: '界面语言', chunkMs: '音频块大小', vad: '客户端 VAD', macBackend: 'macOS 音频后端', sckit: 'ScreenCaptureKit', blackhole: 'BlackHole（实验性）', invalidKeyFormat: 'API Key 格式无效，应以 "sk-" 开头' },
  nav: { control: '控制', log: '字幕记录', style: '字幕样式', general: '通用', advanced: '高级', debug: '调试' },
  error: { noKey: '请先在通用设置中配置 API Key', sckit: '未获得屏幕录制权限。请前往系统设置 -> 隐私与安全性 -> 屏幕录制，或切换为 BlackHole 后端。' },
  screenRecording: { denied: '未获得屏幕录制权限。点击下面按钮重新申请；如果你刚刚在系统设置里允许了 EchoLens，返回应用后会自动重新检查。', restartRequired: '屏幕录制权限已经授予，但 macOS 需要重启 EchoLens 后才会把系统音频采集能力应用到当前进程。', request: '申请录屏权限', restart: '立即重启', refresh: '重新检查' },
  mic: { permissionDenied: '麦克风权限未授权，请在系统设置中允许 EchoLens 访问麦克风' },
  windows: { systemAudioNotSupported: 'Windows 不支持系统输出音频采集。请使用虚拟音频线（如 VB-Cable）并选择麦克风输入。' },
  debug: { title: '调试日志', clear: '清空', copyAll: '复制全部', all: '全部' },
}
