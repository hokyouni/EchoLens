export default {
  engine: { start: '開始', stop: '停止', starting: '起動中…', running: '実行中', stopping: '停止中', stopped: '停止' },
  audio: { source: 'オーディオソース', system: 'システム出力', mic: 'マイク入力' },
  lang: { source: '認識言語', target: '翻訳先', auto: '自動検出', none: '翻訳なし' },
  caption: { log: 'キャプションログ', clear: 'クリア', exportSrt: 'SRT エクスポート', exportJson: 'JSON エクスポート', preparing: 'キャプションウィンドウを起動中…', waiting: '音声入力を待機中…', hideWindow: 'キャプションウィンドウを非表示', openSettings: '設定ウィンドウを開く', clickThrough: 'クリックスルー - クリックが下のウィンドウに透過', cancelClickThrough: 'クリックスルー解除 - ウィンドウをクリック可能に', alwaysOnTop: '常に最前面に表示', cancelAlwaysOnTop: '最前面表示を解除' },
  style: { editor: 'キャプションスタイル', preview: 'リアルタイムプレビュー', presets: 'プリセット', text: 'テキスト', bg: '背景', window: 'ウィンドウ', save: '保存', reset: 'デフォルトにリセット' },
  settings: { general: '一般設定', advanced: '詳細設定', apiKey: 'API キー', apiKeySet: '● 設定済み', apiKeyUnset: '○ 未設定', apiKeyEdit: '変更', apiKeyClear: 'クリア', uiLang: 'UI 言語', chunkMs: 'チャンクサイズ（ms）', vad: 'クライアント VAD', macBackend: 'macOS オーディオバックエンド', sckit: 'ScreenCaptureKit', blackhole: 'BlackHole（実験的）', invalidKeyFormat: '無効なキー形式です。DashScope API キーは "sk-" で始まります' },
  nav: { control: 'コントロール', log: 'ログ', style: 'スタイル', general: '一般', advanced: '詳細', debug: 'デバッグ' },
  error: { noKey: '一般設定で API キーを設定してください。', sckit: '画面収録の権限がありません。システム設定 -> プライバシーとセキュリティ -> 画面収録、または BlackHole に切り替えてください。' },
  screenRecording: { denied: '画面収録の権限がありません。下のボタンから再申請してください。システム設定で EchoLens を許可した直後なら、この画面に戻ると自動で再確認します。', restartRequired: '画面収録の権限は付与されていますが、macOS では EchoLens を再起動しないと現在のプロセスでシステム音声キャプチャを使えません。', request: '権限を申請', restart: '今すぐ再起動', refresh: '再確認' },
  mic: { permissionDenied: 'マイクの許可がありません。システム設定でEchoLensのマイクアクセスを許可してください。' },
  windows: { systemAudioNotSupported: 'Windowsではシステム出力オーディオのキャプチャはサポートされていません。仮想オーディオケーブル（VB-Cableなど）を使用し、マイク入力を選択してください。' },
  debug: { title: 'デバッグログ', clear: 'クリア', copyAll: 'すべてコピー', all: 'すべて' },
}
