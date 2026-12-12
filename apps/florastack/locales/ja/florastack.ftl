# The desktop app's Japanese strings (Project Fluent: https://projectfluent.org/). A draft that no one who speaks
# Japanese has reviewed yet, so LANGUAGES marks it beta (book/src/dev/translating.md). The system's fonts draw it
# (fonts.rs): egui's own have no Japanese characters.
#
# How it is written: buttons, menu items and commands are short noun phrases ("コマを位置合わせ"); explanations are in
# the polite です・ます form. Japanese has no plural forms, so selectors keep only *[other], with [0] where English
# says something else for none. Numbers keep the decimal point. 「」 are the quotation marks; full-width punctuation
# (、。：（）) in sentences, ASCII parentheses around units in labels.
#
# Glossary:
#   frame               コマ; an animation's frames are フレーム
#   stack, to stack     スタック, 合成する; stacking: 合成; focus stacking: 深度合成
#   output, result      合成結果, 結果
#   master frame        基準コマ
#   alignment           位置合わせ; shift, scale, rotation: 移動, 拡大率, 回転
#   framing             画角
#   pyramid             ピラミッド
#   depth map           深度マップ
#   weighted average    加重平均
#   wavelet             ウェーブレット
#   slab                ブロック
#   tile                タイル
#   grit                粒状 (setting-grit, which lessens it when raised: 粒状ノイズ抑制)
#   contrast threshold  コントラストしきい値
#   halo                ハロー
#   focus, in focus     ピント, ピントが合った; sharp: シャープ; sharpening: シャープ
#   retouch             レタッチ
#   brush, stroke, dab  ブラシ, ストローク, タッチ
#   source              ソース
#   layer               レイヤー
#   adjustment          補正; a setting is a 設定, so that the two aren't confused
#   mask                マスク; feather: ぼかし; subject: 被写体; range: 範囲
#   develop (RAW)       現像
#   preset              プリセット
#   job                 ジョブ
#   preview             プレビュー
#   filmstrip           フィルムストリップ
#   focusing rail       レール
#   display             ディスプレイ
#   trash               ゴミ箱
#   to remove           削除 (from the project); to delete for good: 完全に削除

untitled = 無題
title-unsaved = { $name }（未保存）

## Menus

menu-file = ファイル
menu-edit = 編集
menu-stack = スタック
menu-view = 表示
menu-language = 言語 (Language)
menu-help = ヘルプ
menu-recent = 最近使ったプロジェクト
menu-recent-none = 最近使ったプロジェクトはありません
menu-about = { $name } について

## Actions: menu items, the command palette and Help > Shortcuts

action-new = 新規プロジェクト
action-open = プロジェクトを開く…
action-add-frames = コマを追加…
action-import-stacks = フォルダーからスタックを読み込む…
action-import-stacks-web = ファイルからスタックを読み込む…
action-save = 保存
action-save-as = 名前を付けて保存…
action-close = プロジェクトを閉じる
action-quit = 終了
action-undo = 取り消し
action-undo-named = 取り消し：{ $what }
action-redo = やり直し
action-redo-named = やり直し：{ $what }
action-palette = コマンドパレット…
action-align = コマを位置合わせ
action-preview = スタックのプレビュー
action-stack = コマを合成
action-cancel-jobs = 実行中のジョブをキャンセル
action-zoom-fit = ウィンドウに合わせる
action-zoom-100 = 100% で表示
action-zoom-200 = 200% で表示
action-zoom-in = 拡大
action-zoom-out = 縮小
action-next-frame = 次のコマ
action-previous-frame = 前のコマ
action-remove-frame = コマを削除
action-toggle-theme = ダークとライトを切り替え
action-shortcuts = キーボードショートカット
action-preferences = 環境設定…
action-brush-smaller = ブラシを小さく
action-brush-larger = ブラシを大きく

## Workflow tabs

tab-stack = 合成
tab-retouch = レタッチ
tab-adjust = 補正
tab-export = 書き出し
tab-batch = 一括処理
tab-capture = 撮影
capture-workflow = カメラのフォーカスブラケット機能か、撮影した写真を監視フォルダーに保存するテザー撮影アプリを使ってください。進行中のスタックがビューアーに表示されます。
capture-windows = 内蔵のカメラ制御は Linux と macOS で libgphoto2 を使います。Windows ではカメラメーカーのテザー撮影アプリを使ってください。
capture-help = 撮影の流れと機器の設定
capture-input = 監視する撮影フォルダー
capture-output = 結果フォルダー
capture-preset = プリセットファイルまたは builtin:id
capture-choose-preset = 内蔵プリセットを選択
capture-watch = フォルダーを監視して合成
capture-calculator = 回折によるステップ計算
capture-magnification = 撮影倍率（像 / 物体）
capture-aperture = 表示絞り値 (F 値)
capture-pitch = センサーの画素ピッチ (µm)
capture-calculate = ステップを計算
capture-use-step = 推奨のレール間隔を使う
capture-rail = シリアル接続のレール
capture-port = シリアルポート
capture-baud = ボーレート
capture-arduino = 自作 Arduino の行プロトコル
capture-marlin = Marlin G コード（X 軸）
capture-zaber = Zaber ASCII（使用不可）
capture-calibration = コントローラー 1 ステップあたりのマイクロメートル
capture-travel = ゼロ点からの移動上限 (µm)
capture-zero = 接続する前に、安全な物理的ゼロ点を決めてください。停止したあとは、既知のゼロ点で接続し直す必要があります。
capture-connect-rail = レールを接続
capture-disconnect-rail = レールを切断
capture-jog = レールを 1 ステップ動かす
capture-camera = カメラとレンズ
capture-focus-note = コンティニュアス AF を切り、ピントリングには触れないでください。不確かな動きがあったら、マークをリセットしてください。レンズのパルスには校正された物理的な間隔がありません。
capture-connect-camera = カメラを接続
capture-disconnect-camera = カメラを切断
capture-live-view = ライブビューを更新
capture-near = ピントを 1 パルス近くへ
capture-far = ピントを 1 パルス遠くへ
capture-mark-near = 近点をマーク
capture-mark-far = 遠点をマーク
capture-invalidate = レンズのマークをリセット
capture-frames = 写真の枚数（レンズの両端を含む）
capture-step = レール間隔 (µm、符号付き)
capture-settle = 移動後の待ち時間 (ms)
capture-timeout = 外部撮影のタイムアウト (ms)
capture-lens = レンズのマーク間でブラケット撮影
capture-controller = コントローラーのシャッターとテザー撮影のファイル
capture-external = 各位置で外部からの写真を待つ
capture-built-in = 内蔵のカメラ撮影
capture-start = 連続撮影して合成
capture-stop = 撮影を停止
capture-progress = 合成したコマ：{ $frames }
capture-preset-insect = 昆虫マクロ
capture-preset-product = 商品撮影
capture-preset-landscape = 風景
capture-preset-microscope = 顕微鏡

## Jobs

job-cancel = キャンセル
job-cancelling = キャンセル中…
job-eta = { $stage }、残り { $time }

## Status line

notice-dismiss = 閉じる
notice-saved-as = { $path } として保存しました
notice-no-stacks = そのフォルダーにスタックは見つかりませんでした。
notice-no-stacks-web = それらのファイルにスタックは見つかりませんでした。
notice-exported = { $count } 個のファイルを { $folder } に書き出しました
notice-downloaded = { $count } 個のファイルをダウンロードしました
web-files-too-large = これらのファイルは { $size } GB あり、ページにはすでに { $held } GB あります。ブラウザーのページに置けるファイルは { $limit } GB までです。コマを減らすか小さいコマ（たとえば TIFF ではなく JPEG）を追加するか、デスクトップアプリで合成してください。
device-gpu = GPU：{ $name }
device-cpu = CPU

## Frame list

frames-heading = コマ
frames-empty = ここにコマかフォルダーをドロップするか、追加してください：
frames-empty-web = ここにコマをドロップするか、追加してください：
frames-enabled = このコマをスタックに使う
frames-check = { $missing ->
    [0] 追加したあとにファイルが変わったコマが { $changed } 枚あります。
   *[other] ファイルが見つからないコマが { $missing } 枚あります{ $changed ->
        [0] 。
       *[other] 。ほかに { $changed } 枚のファイルが変わっています。
    }
}

flag-limit = 上限
flag-limit-help = 位置合わせが上限（移動、拡大率、回転）に達し、それを超えるところでした。
flag-low-score = 一致度が低い
flag-low-score-help = このコマと隣のコマの一致度が最低一致度を下回りました。
flag-repeating-pattern = 繰り返し模様
flag-repeating-pattern-help = 繰り返し模様が複数の位置で一致します。位置合わせが 1 周期ずれているかもしれません。
flag-no-match = 一致なし
flag-no-match-help = このコマには隣のコマと共通する細部がありません。
flag-not-refined = 微調整なし
flag-not-refined-help = 基準コマに対する微調整で十分に一致しなかったため、連鎖による推定のままです。
flag-out-of-focus = ピント外れ
flag-out-of-focus-help = このコマにはピントの合った細部がありません。印を付けるだけです。何も加えないなら外してください。
flag-moved = 動き
flag-moved-help = 隣のコマに対して被写体の一部が動きました。
flag-off-trend = 傾向外
flag-off-trend-help = このコマの移動、拡大率、回転が、隣のコマから予想される値から大きく外れています。ほかはコマごとに滑らかに変わるスタックなので、ピント順に並んでいない（「拡大率で並べ替え」で正しい位置に戻ります）、カメラがぶつかった、あるいは位置合わせがずれた可能性があります。そこでフィルムストリップを再生し、合わなければこのコマを外してください。
frame-master-help = ほかのコマを合わせる基準のコマで、処理順で選ばれます。別のコマを右クリックすると、そのコマを基準にできます。
frame-master-chosen-help = ほかのコマを合わせる基準のコマで、あなたが選びました。右クリックすると、スタックが選び直します。
frame-make-master = 基準にする
tip-make-master = ほかのコマをこのコマに合わせ、明るさと色もこのコマにそろえます。位置合わせ済みのスタックは、コマを読み直さずにこのコマ基準に切り替わります。
frame-master-automatic = 基準コマをスタックに選ばせる
tip-master-automatic = 処理順で基準コマを選び直します。既定では、スタックの画角の狭い端のコマです。

## Stack tab

stack-no-project = プロジェクトを開くか、コマを追加して始めてください。
step-frames = 1. コマ：{ $count }
step-align = 2. 位置合わせ
step-stack = 3. 合成
stack-align = 位置合わせ
tip-align = コマどうしの位置を合わせ、「位置合わせ」でチェックした項目を補正します。
stack-check-frames = コマを確認
tip-check-frames = コマを読み込んで、すべて同じサイズかを確かめ、撮影したまま使います。プレビューと合成は、先にこれを自動で行います。
align-enabled = コマを位置合わせ
tip-align-enabled = ほかのソフトで位置合わせ済みのコマや、何も動かさずフォーカスブリージングのないレンズで撮ったコマではオフにしてください。撮影したまま合成され、位置合わせの時間と印が省かれます。
stack-preview = プレビュー
stack-run = コマを合成
stack-show-preview = プレビューを表示
tip-preview = 4 分の 1 のサイズで数秒のうちに合成し、完全なスタックの仕上がりを確かめます。設定を変えると自動で行われます。
tip-stack = 位置合わせしたコマをフルサイズで新しい合成結果にまとめます。処理はバックグラウンドで進むので、そのあいだも設定の変更やプレビューができます。
align-none = まだ位置合わせしていません。
align-off = 位置合わせはオフです。コマは撮影したまま合成されます。
align-as-shot = { $count } 枚のコマを確認しました。撮影したまま合成します。
align-summary = { $count } 枚中 { $aligned } 枚を位置合わせ、{ $flagged } 枚に印、{ $rejected } 枚を除外。
align-changed = 位置合わせのあとで位置合わせの設定が変わりました。もう一度位置合わせしてください。
align-develop-changed = 位置合わせのあとで現像の設定が変わりました。もう一度位置合わせしてください。
align-defects-changed = 位置合わせのあとでゴミとホットピクセルのマスクが変わりました。もう一度位置合わせしてください。
align-moved = 位置合わせのあとでコマの順序が変わりました。もう一度位置合わせしてください。
align-order-changed = 処理順が変わりました。「位置合わせ」でコマを読み直さずにスタックを並べ直します。
align-out-of-order = { $count } 枚のコマが撮影倍率の順に並んでいません。スタックがピント順になっていません。
align-sort = 拡大率で並べ替え
tip-align-sort = コマを撮影倍率の順、つまりピント順に並べ替え、もう一度位置合わせします。それまでは、各コマはピントが最も近いとは限らない隣のコマに合わせられ、「狭い」画角が最も狭いとは限らないコマの画角を保つことがあります。
align-missing = まだ位置合わせしていないコマが { $count } 枚あります。もう一度位置合わせしてください。
learn-more = 詳しく
help-title = ヘルプ
help-missing = このバージョンのガイドにはその節がありません。
help-online = ガイド全体をオンラインで開く

stack-method = 方式
method-pyramid = ピラミッド
method-depth-map = 深度マップ
method-average = 加重平均
method-wavelet = ウェーブレット
method-both = 両方（ピラミッドと深度マップ）
tip-method-pyramid = 最もシャープな細部をスケールごとに選びます。最も万能で、毛、剛毛、触角のように近くと遠くの細部が重なる場所に最適です。コントラストとノイズが少し増えることがあります。
tip-method-depth-map = 各画素を、最もシャープなコマから取ります。色と滑らかな背景を撮影したまま保ち、コントラストしきい値が必要です。細部が重ならない被写体に最適ですが、輪郭にハローが残ることがあります。
tip-method-average = すべてのコマを、シャープさで重み付けして混ぜます。速く滑らかですが、ほかの方式より甘くなります。手早い結果や単純な被写体に。
tip-method-wavelet = ピラミッドと同じく最もシャープな細部をスケールごとに選び、最も細かい細部を少し多く残します。ノイズはほぼ同じです。CPU だけで合成し、ピラミッドの数倍の時間がかかります。
tip-method-both = 同じコマからピラミッドと深度マップの合成結果を作り、比べたり一方を他方からレタッチしたりできます。

setting-radius = 半径
setting-smoothing = 平滑化
tip-radius = シャープさを測る範囲の大きさ（ピクセル）。ノイズが細部と見なされるときは上げ、細い毛のような細部を残すには下げます。
tip-smoothing = 結果があるコマから次のコマへ移る緩やかさ（ピクセル）。継ぎ目やハローを隠すには上げ、細部がにじんで見えるときは下げます。
tip-radius-pyramid = ピラミッド方式には半径も平滑化もなく、細部をスケールごとに選びます。主な設定「粒状ノイズ抑制」は「詳細設定」にあります。
tip-radius-wavelet = ウェーブレット方式には半径も平滑化もなく、細部をスケールごとに選びます。設定は「詳細設定」にあります。

align-terms = 位置合わせ
align-shift = 移動
align-scale = 拡大率
align-rotation = 回転
align-brightness = 明るさ
tip-align-shift = 左右や上下に動いたコマを補正します。カメラが固定され被写体も動かない場合を除いて、オンのままにしてください。
tip-align-scale = ピントの移動（フォーカスブリージング）やレールによるカメラの移動で変わる撮影倍率を補正します。ほとんどのスタックではオンのままにしてください。
tip-align-rotation = わずかに回転したコマを補正します。回転しないレールで撮ったスタックではオフにすると、位置合わせが速く安定します。
tip-align-brightness = 各コマの明るさを基準コマにそろえます。ちらつく照明や露出のずれに。
align-white-balance = ホワイトバランス
tip-align-white-balance = 各コマの色を基準コマにそろえます。オートホワイトバランスで撮った JPEG や、色の変わる光に。明るさではなく色を変えます。

setting-framing = 画角
framing-narrow = 狭い
framing-wide = 広い
framing-common = 共通
tip-framing-narrow = スタックの狭い端の画角に切り抜きます。すべてのコマがすべての画素を覆います。安全な既定値です。
tip-framing-wide = 最も広い画角を保ちます。端はより少ないコマから作られ、どのコマも覆わない部分は透明になります。
tip-framing-common = 位置合わせ後にすべてのコマが覆う範囲に切り抜きます。

advanced = 詳細設定
setting-grit = 粒状ノイズ抑制
tip-grit = 最も細かい細部を、最もシャープな 1 枚だけから取らずに、シャープなコマから混ぜる度合い。滑らかな部分のざらついたノイズを減らすには上げ、細かい質感をくっきりさせるには下げます。
setting-range-limit = 範囲制限
tip-range-limit = 各画素を、その場所でのコマの明るさの範囲内に保ち、ピラミッド方式で生じうるハローや行き過ぎを防ぎます。コントラストを上げたいときだけ下げてください。
setting-levels = レベル数
tip-levels = ピラミッドの細部スケールの数（0 で画像サイズから選択）。変える必要はめったにありません。
setting-tone = トーン
tone-compress = 圧縮
tone-clip = クリップ
tone-keep = 保持（クリップなし）
tip-tone = ピラミッドが白や黒の外へ押し出したわずかな値の扱い：滑らかに圧縮して戻す、クリップする、または 32 ビットファイルで後から編集できるよう残す。
setting-decisions = 選択の単位
decisions-luminance = 輝度で
decisions-channels = チャンネルごと
tip-decisions = 最もシャープな細部を全色まとめて 1 回選ぶか、色チャンネルごとに選ぶか。チャンネルごとは色にじみに効くことがありますが、色がずれることがあります。
setting-noise-floor = ノイズの下限
tip-noise-floor = コマのノイズの量（白に対するパーセント、0 でオフ）。これより弱い細部はノイズとして扱われ、最もノイズの多いコマから取らずに複数のコマから混ぜます。高感度のコマでは上げてください。高すぎると細部が甘くなります。
setting-window = ウィンドウ
window-small = 3 px
window-large = 5 px
tip-window = ウェーブレット方式が細部を測る幅（ピクセル）。3 は細部に最も忠実で、5 はノイズをより無視します。
setting-lowpass = 大まかなトーン
lowpass-focus = シャープなコマから
lowpass-average = 平均
lowpass-select = 最も多く選ばれたコマ
tip-lowpass = ウェーブレット方式が大まかなトーンを取る元：各場所でピントの合ったコマ（既定）、全コマの平均（暗い物体が明るくなることがあります）、または最も多く選ばれた 1 枚のコマ（滑らかな背景にむらが出ることがあります）。
setting-wavelet = フィルター
wavelet-bior22 = Bior 2.2
wavelet-db2 = Daubechies 2
tip-wavelet = ウェーブレットのフィルター。既定の Bior 2.2 は対称で輪郭の位置を保ちます。Daubechies 2 は比較用の代替です。
setting-consistency = 整合フィルター
tip-consistency = ノイズによって孤立して選ばれたコマを、周りで選ばれたコマに置き換えます。オンのままにしてください。
setting-power = 強さ
tip-power = 混ぜるときに最もシャープなコマが勝つ強さ。くっきりさせるには上げ、滑らかにするには下げます。
threshold-when-stacking = コントラストしきい値は合成するときに決めます。

align-heading = 位置合わせ
align-refine = 基準コマで微調整
tip-align-refine = 各コマを基準コマに直接合わせ直し、長いスタックで小さな誤差が積み重ならないようにします。隣のコマなら除外したような場合でも、基準コマに一致するコマは残します。似たコマの浅いスタックに特に効きます。
align-max-shift = 最大移動 (%)
align-max-scale = 最大拡大率変化 (%)
align-max-rotation = 最大回転 (°)
tip-align-limits = 位置合わせが基準コマに対してコマを動かし、拡大縮小し、回転できる限度。上限に達して印が付くコマがあるときは上げてください。
align-min-score = 最低一致度
tip-align-min-score = 位置合わせ済みとみなすために、コマが隣のコマとどれだけ一致すべきか（0〜1）。細部の少ない難しいスタックでは下げてください。
align-reject = 失敗したコマを除外
tip-align-reject = 位置合わせに失敗したか上限に達したコマを外します。オフなら印を付けるだけです。
align-resolution = 位置合わせの解像度
tip-align-resolution = 位置合わせのためにコマを縮小するサイズ（ピクセル）。位置合わせはすでにサブピクセル精度で、値を上げても時間がかかるわりに得るものは少しです。
align-automatic-order = 狭い端から始める
tip-align-automatic-order = 画角の狭いほうの端から位置合わせし、すべてのコマが合成結果を覆うようにします。
align-reverse-order = 順序を逆にする
tip-align-reverse-order = スタックを反対の端から処理します。
align-min-sharp = ピント外れの限度
tip-align-min-sharp = ピントの合った細部がこれより少ないコマ（スタックの最初と最後のぼけたコマなど）に印を付け、外せるようにします。
align-min-motion = 印を付ける最小の動き (px)
tip-align-min-motion = コマのピントが合った部分で、被写体の一部が前のコマに対してこのピクセル数以上動いたコマに印を付けます。
align-detect-defects = ゴミとホットピクセルを検出
tip-align-detect-defects = すべてのコマで同じ位置にあるゴミとホットピクセルを見つけ、位置合わせの前に消します。
stack-reset = 合成の設定をリセット
align-reset = 位置合わせの設定をリセット

threshold-title = コントラストしきい値
threshold-text = 黒い部分はしきい値を下回っています。滑らかすぎるかぼけていて、どのコマが最もシャープか判断できないため、深度は周りから補われます。ノイズと滑らかな背景が黒くなり、被写体の細部が見えたままになるまで上げてください。
threshold-auto = 自動
threshold-percentile = パーセンタイル
threshold-level = レベル
tip-threshold-mode = 自動は画像からしきい値を選び、パーセンタイルは少なくともその割合の画像を補い、レベルはコントラストを直接指定します。
tip-threshold = ドラッグしてしきい値を上げ下げすると、画像が追従します。
threshold-measuring = ピントを測定中…
threshold-below = 画像の { $share }% がしきい値を下回っています。
threshold-continue = 続ける

outputs-heading = 合成結果
output-compare = 比較
tip-compare = 2 つの合成結果を選んで、並べて、または分割線で比較します。
compare-split = 分割
compare-side = 並べて表示
compare-hint = 比較する合成結果を 2 つ選んでください。
made-auto = 自動しきい値
made-percentile = 補完 { $value }%
made-level = しきい値 { $value }

## Filmstrip

film-play = 再生
film-stop = 停止
film-as-shot = 撮影時のまま
film-aligned = 位置合わせ後
film-crop = 100% 切り抜き
film-crop-make = 100% で切り抜く
tip-film-crop = すべてのコマをフルサイズで読み込み、ビューアーに表示中の範囲を位置合わせして切り抜きます。小さなプレビューでは見えない数ピクセルの動きをフィルムストリップで再生できます。コマを 1 回読み込むのとほぼ同じ時間がかかります。
tip-film-crop-play = 小さなプレビューの代わりに 100% の切り抜きを再生します。
tip-film = サムネイルの上を上下にドラッグすると、スタックをコマ送りで再生し、コマ間で動いたものを見つけられます。Esc でビューアーに戻ります。
film-thumbnail = { $name } のプレビュー
tip-film-as-shot = 位置合わせ後ではなく撮影時のままコマを再生します。位置合わせ自体の補正が動きとして見えます。
film-caption = コマ { $index } / { $count }：{ $name }（{ $how }）
quality-master = 基準
quality-rejected = 除外
quality-score = 一致度 { $score }
quality-tip = 一致度 { $score } · 移動 { $x }, { $y } px · 拡大率 { $scale }% · 回転 { $rotation }° · 明るさ ×{ $gain }
quality-tip-white-balance = ホワイトバランス：赤 ×{ $red } · 緑 ×{ $green } · 青 ×{ $blue }

## Retouch tab

retouch-nothing = まずコマを合成してください。レタッチは合成結果に描画します。
retouch-output = 合成結果
retouch-pick-output = 合成結果を選択
retouch-opening = 合成結果をレタッチ用に開いています…
retouch-repainting = ストロークを描き直すためにソースを読み込んでいます…
retouch-hint = 右のパネルでレタッチする合成結果を選んでください。
retouch-layers = レイヤー
retouch-no-layers = レイヤーはまだありません。最初のストロークで作られます。
retouch-layer = { $name }（ストローク { $strokes }）
retouch-left-out = { $layer } の { $strokes } 本のストロークは、{ $why ->
    [frame-removed] プロジェクトから削除されたコマ { $source }
    [frame-not-aligned] 位置合わせに含まれなくなったコマ { $source }
   *[output-removed] 削除された合成結果 { $source }
} から描画するため、ストロークを描き直すときには省かれます。
tip-left-out = 表示中の結果には、ソースがあったときに描いたこれらのストロークがまだ残っていることがあります。取り消し、レイヤーの非表示、書き出しではストロークをこれらなしで描き直します。コマを追加し直して位置合わせし直すと元に戻ります。
tip-layer-visible = このレイヤーのストロークを表示または非表示にします。
tip-layer-active = ストロークはこのレイヤーに入ります。
retouch-add-layer = レイヤーを追加
retouch-remove-layer = レイヤーを削除
retouch-source = ソース
retouch-standin = ソース：コマの読み込み中はプレビュー
retouch-source-frame = コマ：{ $name }
retouch-source-output = 合成結果：{ $name }
retouch-source-none = ソースはまだありません。コマか合成結果を選ぶか、合成結果を Ctrl+クリックしてください。
retouch-source-loading = ソースを読み込んでいます…
retouch-frame = コマ
retouch-other-output = ほかの合成結果
retouch-pick = 選択…
retouch-follow = 最もシャープなコマに追従
tip-follow = ポインターが合成結果の 1 点に止まっているあいだ、その点が最もシャープなコマがソースになります。
retouch-jump-hint = 合成結果の点を Ctrl+クリックすると、その点が最もシャープなコマを使います。
retouch-map = 最もシャープなコマを調べる
tip-map = コマのピントを一度測り、点をクリックするとその点が最もシャープなコマへ移れるようにします。
retouch-mapping = 最もシャープなコマを調べています…
retouch-brush = ブラシ
brush-details = 細部
brush-pixels = ピクセル
brush-darken = 暗く
brush-lighten = 明るく
brush-eraser = 消しゴム
tip-brush-details = ソースの細部を、明るさと色を合成結果にそろえてなじむように描き、細かい細部がある所は境界を硬くします。ほとんどのレタッチに使うブラシです。
tip-brush-pixels = ソースをそのまま、設定した硬さで描きます。
tip-brush-darken = ソースが結果より暗い所だけを描きます。明るい背景の上の暗い剛毛や毛に。
tip-brush-lighten = ソースが結果より明るい所だけを描きます。暗い背景の上の明るい毛に。
tip-brush-eraser = 合成したときのままの合成結果に戻します。
brush-size = サイズ
tip-brush-size = ブラシの直径（合成結果のピクセル）。[ と ] で小さく、大きくします。
brush-hardness = 硬さ
tip-brush-hardness = 縁がぼけ始める前に、ブラシのどこまでが完全に描くか。低いとなじむ柔らかい縁、高いとくっきりした縁になります。
brush-opacity = 不透明度
tip-brush-opacity = ストロークが描く強さ。
brush-pressure = ペンの筆圧を使う
tip-brush-pressure = システムが筆圧を伝える環境（Windows）では、ペンの筆圧でブラシが小さくなります。
retouch-boost = 明るさの持ち上げ
tip-boost = 暗い部分で作業できるよう、両方の画像を明るく表示します。見え方だけが変わり、合成結果は変わりません。

## Export tab

export-nothing = まずコマを合成してください。各スタックが書き出せる合成結果になります。
export-settings = 書き出し設定
export-format = 形式
tip-export-format = 編集には TIFF、ウェブ用の可逆形式には PNG、共有には JPEG、スタックを RAW ファイルとして現像するには DNG、合成作業には 32 ビット浮動小数点の OpenEXR。
export-depth = ビット深度
tip-export-depth = 16 ビットは後の編集でも滑らかな階調を保ちます。最終的な画像なら 8 ビットで十分です。32 ビット浮動小数点はすべての値と拡張範囲を保ちます。16 ビット浮動小数点は拡張範囲を約半分のサイズのファイルに、約 3 桁の精度で保ちます。
export-depth-8 = 8 ビット
export-depth-16 = 16 ビット
export-depth-32 = 32 ビット浮動小数点
export-depth-16-float = 16 ビット浮動小数点
export-compression = 圧縮
tip-tiff-compression = Deflate と LZW は何も失わずにファイルを小さくします。無圧縮のファイルはどのソフトでも開けます。
tip-exr-compression = ZIP はほとんどの画像に、PIZ はノイズの多い画像に向きます。どれも何も失いません。
tip-dng-compression = ロスレス JPEG（16 ビットファイル）と Deflate（32 ビット浮動小数点ファイル）は、何も失わずにファイルを小さくします。
compression-none = なし
compression-deflate = Deflate
compression-lzw = LZW
compression-zip = ZIP
compression-zips = ZIP（1 行ずつ）
compression-piz = PIZ
compression-rle = RLE
compression-lossless-jpeg = ロスレス JPEG
export-exr-half = 半精度浮動小数点
tip-exr-half = 16 ビット浮動小数点：サイズは半分、精度は下がります。
export-jpeg-quality = 画質
tip-jpeg-quality = 残しておく画像なら 90〜95、ウェブ用なら 75〜85。
export-subsampling = 色の細部
tip-jpeg-subsampling = 完全な色の細部（4:4:4）は細い色付きの輪郭を保ちます。4:2:0 はファイルが小さくなります。
subsampling-444 = 完全 (4:4:4)
subsampling-422 = 横方向に半分 (4:2:2)
subsampling-420 = 4 分の 1 (4:2:0)
export-dng-look = 仕上がり
tip-dng-look = 処理済みはスタックの色をそのまま保ち、未処理は色を RAW 現像ソフトに任せます。
dng-look-rendered = 処理済み
dng-look-raw = 未処理
export-dng-preview = プレビューを埋め込む
tip-dng-preview = ファイルの先頭に置く小さな画像で、ファイルブラウザーが現像せずに表示します。
export-extended-range = 拡張範囲を保持
tip-extended-range = 通常の範囲に収める前の、黒と白を超えるスタックの値を保ち、浮動小数点で編集できるようにします。保存できるのは浮動小数点のファイルだけです。
export-profile = カラープロファイル
export-profile-input = コマのプロファイルを保持
tip-profile-input = コマの撮影時または書き出し時のプロファイルを、ファイルに埋め込みます。
export-profile-srgb = sRGB
tip-profile-srgb = ウェブとほとんどの画面の色。共有には最も安全な選択です。
export-profile-pro-photo = 広色域 (ProPhoto RGB)
export-profile-rec2020 = 広色域 (Rec. 2020)
tip-profile-wide = sRGB に収まらない鮮やかな色を保ち、編集に使います。共有する前に sRGB に変換してください。
export-metadata = メタデータをコピーするコマ
tip-export-metadata = コマのカメラ、レンズ、露出、日時、場所、キーワードを、ファイルに入れます。
tip-metadata-frame = ファイルがメタデータを受け取るコマ。コマ一覧の順に 1 から数えます。
export-template = ファイル名
tip-export-template = 拡張子を除いたファイル名。下のトークンは置き換えられます。
export-tokens = トークン：{ $tokens }
export-alongside = 一緒に書き出す
export-depth-map = 深度マップ
tip-export-depth-map = 各点が最もシャープなコマを、合成結果の横に 16 ビットのグレー TIFF で。マスクや 3D に。
export-confidence-map = 信頼度マップ
tip-export-confidence-map = 各点での深度マップの確かさを、合成結果の横に 16 ビットのグレー TIFF で。
export-maps-none = 深度マップと信頼度マップがあるのは、深度マップ方式の合成結果だけです。
export-aligned-frames = 位置合わせしたコマ
tip-export-aligned-frames = 合成結果のキャンバスに位置合わせした各コマを、専用のフォルダーに 16 ビット TIFF ファイルで。ほかのソフトでのレタッチに。
export-aligned-as-output = 合成結果と同じ形式で
tip-export-aligned-as-output = 位置合わせしたコマを、16 ビット TIFF ではなく、上で合成結果に設定した形式、ビット深度、圧縮、カラープロファイルで書き出します。たとえば手早く確認するなら JPEG で。
export-pick = 書き出す合成結果を選んでください。
export-estimate = { $files } 個のファイルで { $size }
export-estimate-about = { $files } 個のファイルで約 { $size }
tip-export-estimate = 圧縮したファイルのサイズは画像によって変わります。メインのファイルのサイズは合成結果のいくつかの切り抜きで測るので少し時間がかかり、近い値ですが正確ではありません。付随するファイルのサイズは推定です。
export-overwrite = 既存のファイルを置き換える
tip-export-overwrite = オフのときは、ファイルを置き換えることになる書き出しは止まり、どのファイルかを知らせます。
export-run = 書き出し…
tip-export-run = 合成結果とそれに付随するものを、選んだフォルダーに書き出します。
export-remove = 合成結果を削除

## Presets

menu-presets = プリセット
presets-built-in = 内蔵プリセット
presets-apply-file = プリセットファイルを適用…
presets-save = プリセットとして保存…
presets-save-title = プリセットとして保存
preset-apply-title = { $name } を適用
preset-apply-groups = 取り込む設定：
preset-apply = 適用
preset-name = 名前
preset-description = 説明
preset-save-groups = 保存する設定：
preset-complete = 既定値も含むすべての設定
tip-preset-complete = オンのとき、プリセットを適用すると、プロジェクトの設定にかかわらずこれらの設定になります。オフのときは、変更した設定だけを持ち、ほかの設定の上に重なります。
preset-save = 保存…
preset-group-develop = RAW 現像
preset-group-align = 位置合わせ
preset-group-stack = 合成
preset-group-output = 書き出し
notice-preset-applied = { $name } を適用しました。
notice-preset-saved = プリセットを { $path } として保存しました
notice-preset-empty = { $name } には設定がありません。

## Batch tab

batch-intro = フォルダー内のすべてのスタック（スタックのフォルダーを集めたフォルダー、またはスタックに分ける 1 つのコマのフォルダー）を、プリセットの書き出し設定に従ってプロジェクトとファイルに合成し、概要を作ります。
batch-input = スタックのフォルダー
batch-output = 結果フォルダー
batch-preset = プリセット
batch-preset-file = プリセットファイル
batch-preset-path = プリセットファイル
batch-method = 方式：{ $method }（合成タブと同じ）
batch-run = 一括処理を実行

## Preferences

prefs-title = 環境設定
prefs-memory = メモリー
prefs-memory-suggested = 推奨値を使う
prefs-memory-installed = このコンピューターのメモリーは { $installed } GB です。推奨値は { $suggested } MiB です。
prefs-memory-unknown = 搭載メモリーがわかりません。推奨値は { $suggested } MiB です。
prefs-memory-help = 合成はこの量まで作業をメモリーに保ちます。それを超える分はディスク上のキャッシュフォルダーに置かれます。遅くなりますが、大きなスタックでもメモリー不足になりません。搭載メモリーの 4 分の 1 なら、残りをシステムとほかのソフトに残せます。
prefs-compute = 処理
prefs-device-auto = テストに合格すれば GPU、それ以外は CPU
tip-device-auto = グラフィックカードが CPU と同じ結果を計算できれば、グラフィックカードで合成します。FloraStack の起動時に確認します。
prefs-device-cpu = CPU のみ
tip-device-cpu = グラフィックカードは使いません。ドライバーの調子が悪いときに。
prefs-device-gpu = ソフトウェアも含むすべての GPU
tip-device-gpu = ソフトウェアレンダラーは正しく計算しますが、CPU より遅くなります。テスト用です。
prefs-test-gpu = GPU をテスト
tip-test-gpu = GPU の自己テストを今もう一度実行します。ドライバーを更新したあとなどに。
prefs-gpu-passed = GPU は合格しました：{ $name }
prefs-gpu-unused = CPU で合成します：{ $reason }
prefs-cache = キャッシュ
prefs-cache-help = 一時プロジェクトと、上のメモリーを超えた作業がここに置かれます。以前に作った一時プロジェクトはそのままの場所に残ります。
prefs-cache-projects = 一時プロジェクト
prefs-cache-tiles = ディスク上の合成作業
prefs-cache-project = 開いているプロジェクトのキャッシュ
prefs-cache-sources = レタッチ用に変形したコマ（プロジェクトのキャッシュ内）
prefs-source-limit = レタッチ用に変形したコマを保つ上限
tip-source-limit = レタッチのソースに使ったコマは、すぐに選び直せるよう、合成結果に合わせて変形した状態で完全な精度のまま保たれます（24 MP で約 300 MB）。上限を超えると、最も長く使っていないものから削除されます。必要になればまた変形され、描いたものは何も変わりません。
prefs-cache-clean = 掃除
prefs-orphan-days = 名前のないプロジェクトをゴミ箱へ移すか尋ねるまで
prefs-days = {" "}日
tip-orphan-days = 名前を付けていないプロジェクトはキャッシュフォルダーに残ります。この期間使われなかったものは、起動時にゴミ箱へ移すかどうか尋ねられます。同意なしには何も消えません。
prefs-temporary-limit = 名前のないプロジェクトの上限
prefs-no-limit = 上限なし
tip-temporary-limit = 名前を付けていないプロジェクトがこれより多くの容量を使うと、古さにかかわらず、最も長く使っていないものも起動時にゴミ箱へ移すか尋ねられます。開いているプロジェクトと最後に使ったプロジェクトは必ず残ります。同意なしには何も消えません。0 で上限なし。
drive-removable = キャッシュフォルダーはリムーバブルドライブにあります。そこからゴミ箱へ移したものは完全に削除されることがあります。
drive-network = キャッシュフォルダーはネットワークドライブにあります。そこからゴミ箱へ移したものは完全に削除されることがあります。
tip-cache-clean = クラッシュした合成がディスクに残したものを削除します。
prefs-autosave = 自動保存
prefs-minutes = {" "}分
prefs-autosave-help = 最初の未保存の変更のあと。0 で自動保存しません。
prefs-appearance = 外観
prefs-theme = テーマ
prefs-theme-dark = ダーク
prefs-theme-light = ライト
prefs-language = 言語
language-system = システムの既定（{ $name }）
language-beta = { $name }（ベータ）
prefs-display = ディスプレイプロファイル
prefs-display-automatic = 自動
tip-display-automatic = ウィンドウがあるディスプレイ用にシステムが持つプロファイル。ウィンドウが別のディスプレイに移ると調べ直します。
prefs-display-srgb = sRGB
tip-display-srgb = ディスプレイにかかわらず、画像を sRGB として表示します。
prefs-display-file = プロファイルファイル
tip-display-file = すべてのディスプレイで使う ICC プロファイルファイル。キャリブレーションソフトで作ったものなど。
prefs-display-help = ビューアーの色をモニターに合わせる方法。システムが自分で色を管理する場合（Windows の自動カラー管理や HDR）、ビューアーは sRGB を送ってシステムに変換させます。
display-profile-using = { $name } で画像を表示しています。
display-srgb-chosen = 画像を sRGB として表示しています。
display-srgb-system = 画像を sRGB として表示しています。システムがこのディスプレイ用に変換します。
display-srgb-none = 画像を sRGB として表示しています。このディスプレイにはプロファイルがありません。
display-srgb-unusable = 画像を sRGB として表示しています。ディスプレイプロファイルを使えません（{ $reason }）。
prefs-privacy = プライバシー
prefs-no-telemetry = { $name } はどこにも何も送りません。テレメトリーも、利用統計も、クラッシュレポートも、アップデートの確認もありません。写真と設定はこのコンピューターに残ります。
prefs-ok = OK

## The viewer

view-hint = ここにコマ、フォルダー、プロジェクトをドロップしてください。
view-hint-web = ここにコマをドロップしてください。
view-loading = 読み込み中…
drop-hint = ドロップして開くか追加

## Banners

orphans-found = しばらく使っていない一時プロジェクト { $count } 個が { $size } MB を使っています。
orphans-trash = ゴミ箱へ移す
orphans-keep = 残す

## Dialogs

cancel = キャンセル
close = 閉じる
browse = 参照…
unsaved-title = 未保存の変更
unsaved-text = プロジェクトに保存されていない変更があります。
unsaved-save = 保存
unsaved-discard = 保存しない
save-as-name = 名前
save-as-folder = 保存先フォルダー
save-as-save = 保存
about-version = バージョン { $version }
about-text = 無料でオープンソースの深度合成ソフト。MIT または Apache 2.0 ライセンスで提供されます。
stacks-title = 見つかったスタック
stacks-found = そのフォルダーに { $count } 個のスタックがあります。追加するものを選んでください：
stacks-found-web = それらのファイルに { $count } 個のスタックがあります。追加するものを選んでください：
stacks-stack = { $first } 以降の { $count } コマ

## Command palette

palette-hint = コマンドか操作を入力…
palette-parameters = パラメーター：
palette-json = JSON で編集
palette-json-tip = パラメーターをフォームではなく JSON で書くか、フォームに戻ります。
palette-form-invalid = 読み取れない JSON 欄があります。先に修正してください。
palette-run = 実行
palette-back = 戻る
palette-nothing = 一致するものがありません。

## Scientific export and annotation controls

export-scientific = 科学用の出力と注釈
export-calibrated-depth = 校正済みの深度（浮動小数点 TIFF、µm）
export-known-step = 撮影ステップがわかっている
export-z-step = 符号付きステップ
export-z-origin = 最初の撮影の Z
export-z-convention = Z は記録された撮影順に従い、無効にしたコマや除外したコマも含みます。負のステップは移動方向を逆にします。
export-contribution-maps = コマごとの寄与マップ
export-alignment-csv = 位置合わせパラメーターの CSV
export-sidecar-always = どの書き出しにも、設定、バージョン、入力のハッシュを記した JSON のサイドカーファイルが付きます。
export-calibration = 対物レンズまたは撮影倍率の校正
calibration-none = 校正なし
calibration-master = 位置合わせの基準コマの画像で 1 マイクロメートルあたりのピクセル数を測ってください。キャンバスの拡大縮小は自動で反映されます。
calibration-name = プロファイル名
calibration-profile = 校正プロファイル
calibration-ppm = 1 マイクロメートルあたりのピクセル数
calibration-save = 校正を保存して使う
calibration-delete = プロファイルを削除
export-annotations = 注釈レイヤーを描画
annotation-remove = レイヤーを削除
annotation-white = 白インク
annotation-text-size = 文字の高さ (px)
annotation-auto-length = スケールの長さを自動にする
annotation-position = 位置
annotation-top-left = 左上
annotation-top-right = 右上
annotation-bottom-left = 左下
annotation-bottom-right = 右下
annotation-style = バーのスタイル
annotation-solid = 塗りつぶし
annotation-bracket = 括弧
annotation-x = 横位置
annotation-y = 縦位置
annotation-add-scale = スケールバーを追加
annotation-scale-name = スケールバー
annotation-label = ラベルの文字
annotation-add-label = 文字ラベルを追加
parallax-title = 3D モデルとステレオ
parallax-relative = ピントによる相対的な深度です。最初のコマが最も遠いときは反転してください。隠れた面は穴のまま残ります。
parallax-confidence = 最低信頼度
parallax-smoothing = 深度の平滑化
parallax-reverse = 深度の向きを反転
parallax-relief = レリーフの高さ
parallax-baseline = ステレオ基線長
parallax-jump = 深度の最大の段差
parallax-resolution = 画像サイズの上限
parallax-grid = メッシュの格子の上限
parallax-frames = アニメーションのフレーム数
parallax-fps = アニメーションの fps
parallax-view = 3D プレビューを作成
parallax-show = 3D レリーフを表示
parallax-orbit = ドラッグで回転、スクロールでズーム、ダブルクリックでリセット。
parallax-glb = GLB を書き出し…
parallax-obj = OBJ を書き出し…
parallax-parallel = 平行法のペアを書き出し…
parallax-cross = 交差法のペアを書き出し…
parallax-anaglyph = 赤青アナグリフを書き出し…
parallax-animation = 揺れる GIF を書き出し…
parallax-exported = 視差の書き出しが完了しました。
relief-gpu-needed = 3D の回転ビューアーには wgpu レンダラーが必要です。

## The Adjust tab

adjust-nothing = まずコマを合成してください。補正は合成結果に適用されます。
adjust-output = 合成結果
adjust-pick-output = 合成結果を選択
adjust-opening = 合成結果を補正用に開いています…
adjust-hint = 右のパネルで補正する合成結果を選んでください。
adjust-before = 補正前
tip-adjust-before = 補正と切り抜きのない、合成したときのままの結果を表示して比べます。
adjust-show-mask = マスクを表示
tip-adjust-show-mask = 選択中のマスクの範囲を赤く色付けします。
adjust-reset = すべてリセット
tip-adjust-reset = この合成結果の補正とマスクをすべて削除します。取り消しで 1 回で元に戻せます。
adjust-geometry = 切り抜きと回転
adjust-rotate-left = 左に回転
tip-adjust-rotate-left = 画像を反時計回りに 90° 回転します。
adjust-rotate-right = 右に回転
tip-adjust-rotate-right = 画像を時計回りに 90° 回転します。
adjust-mirror-horizontal = 左右反転
tip-adjust-mirror-horizontal = 左右を入れ替えます。
adjust-mirror-vertical = 上下反転
tip-adjust-mirror-vertical = 上下を入れ替えます。
adjust-straighten = 角度補正
tip-adjust-straighten = 画像を小さな角度で回転し（値を上げると時計回り）、空いた角のない最大の部分を残します。
adjust-crop = 切り抜き
tip-adjust-crop = 画像全体を表示し、残す部分を枠で囲みます。
adjust-ratio = 縦横比
adjust-ratio-free = 自由
adjust-ratio-original = 元の比率
adjust-crop-done = 完了
tip-adjust-crop-done = 切り抜いた画像を表示します。Enter と Esc でも同じです。
adjust-crop-reset = 切り抜きをリセット
tip-adjust-crop-reset = 角度補正なしで、再び画像全体を残します。
adjust-crop-hint = 枠の角や辺をドラッグしてサイズを変え、内側をドラッグして動かします。
adjust-light = ライト
adjust-color = カラー
adjust-detail = ディテール
adjust-exposure = 露光量
tip-adjust-exposure = 明るさを段数で。+1 で 2 倍の明るさです。
adjust-contrast = コントラスト
tip-adjust-contrast = 中間のグレーを中心にトーンを広げ、または縮めます。
adjust-highlights = ハイライト
tip-adjust-highlights = 明るいトーンの明るさ。下げるとその細部が戻ります。
adjust-shadows = シャドウ
tip-adjust-shadows = 暗いトーンの明るさ。上げると持ち上がります。
adjust-whites = 白レベル
tip-adjust-whites = 白点を動かします。
adjust-blacks = 黒レベル
tip-adjust-blacks = 黒点を動かします。
adjust-temperature = 色温度
tip-adjust-temperature = 合成したときのままの結果より暖かく（上げる）、または冷たく（下げる）。
adjust-tint = 色かぶり補正
tip-adjust-tint = マゼンタ（上げる）またはグリーン（下げる）。
adjust-vibrance = 自然な彩度
tip-adjust-vibrance = すでに鮮やかな色を控えめにする彩度。画像全体のみです。
adjust-saturation = 彩度
tip-adjust-saturation = すべての色を同じように変える彩度。最小で白黒です。
adjust-texture = テクスチャ
tip-adjust-texture = 細かい細部と表面の質感のコントラスト。
adjust-clarity = 明瞭度
tip-adjust-clarity = 中くらいの大きさの細部のコントラスト。上げるとメリハリ、下げると柔らかさが出ます。
adjust-dehaze = かすみの除去
tip-adjust-dehaze = かすみを取り除き、または加えます。
adjust-sharpening = シャープ
tip-adjust-sharpening = 画像をシャープにする度合い。
adjust-sharpen-radius = 半径
tip-adjust-sharpen-radius = シャープが作用する細部の大きさ（ピクセル）。
adjust-sharpen-detail = ディテール
tip-adjust-sharpen-detail = シャープが輪郭より細かい細部をどれだけ優先するか。
adjust-sharpen-masking = マスク
tip-adjust-sharpen-masking = シャープを輪郭に限り、滑らかな部分を守ります。
adjust-noise-reduction = ノイズ軽減
tip-adjust-noise-reduction = 輝度ノイズを滑らかにします。
adjust-noise-detail = ディテール
tip-adjust-noise-detail = ノイズ軽減が残す細部の量。
adjust-color-noise = カラーノイズ
tip-adjust-color-noise = 色の付いた斑点を滑らかにします。
adjust-masks = マスク
adjust-no-masks = マスクはありません。上のスライダーは画像全体を補正します。
tip-adjust-mask-visible = マスクの補正を表示または非表示にします。
adjust-mask-unnamed = マスク { $id }
adjust-add-mask = マスクを追加
adjust-remove-mask = マスクを削除
adjust-shape-subject = シャープな部分
adjust-shape-background = 柔らかい部分
adjust-shape-object = 被写体（AI）
adjust-shape-described = 説明で指定（AI）
adjust-object-hint = 画像の被写体をクリックすると、AI モデルで選択します。
adjust-shape-ai-background = 背景（AI）
adjust-ai = AI による選択
adjust-model-missing = AI による選択には Meta の SAM 3 モデル（3.4 GB）が必要ですが、FloraStack には含まれていません。
adjust-model-download = ダウンロードページ
adjust-model-license = SAM ライセンス
adjust-model-steps = ダウンロードページで Meta のライセンスに同意し、model.safetensors、vocab.json、merges.txt を 1 つのフォルダーにダウンロードして、ここでそのフォルダーを選んでください。
adjust-model-choose = モデルのフォルダーを選択…
tip-adjust-model-choose = FloraStack がファイルを確認し（3.4 GB あるので少し時間がかかります）、フォルダーを記憶します。
adjust-model-checking = モデルのファイルを確認しています…
adjust-ai-working = AI モデルが処理中です… 最初の選択ではモデルを読み込んで画像を解析するため、1 分ほどかかることがあります。
adjust-describe-hint = 選択するもの（英語で。例：insect）
adjust-describe-select = 選択
adjust-object-selected = AI モデルが選択しました。もう一度クリックすると追加、Alt+クリックで一部を除外します。
adjust-described = AI モデルが「{ $text }」と見なすものすべて。
adjust-shape-depth = 深度範囲
adjust-shape-linear = 線形グラデーション
adjust-shape-radial = 円形グラデーション
adjust-shape-brush = ブラシ
adjust-shape-luminance = 輝度範囲
adjust-shape-color = カラー範囲
adjust-shape-whole = 画像全体
adjust-mask-name = 名前
adjust-invert = 反転
tip-adjust-invert = 代わりに、マスクが外している部分を選択します。
adjust-refine = 境界を調整
tip-adjust-refine = マスクの境界を画像の輪郭に沿わせます。
adjust-amount = 適用量
tip-adjust-amount = マスクが補正を適用する強さ。
adjust-components = 形状
adjust-op-add = 追加
adjust-op-subtract = 減算
adjust-op-intersect = 交差
adjust-remove-component = 削除
tip-adjust-remove-component = この形状をマスクから削除します。
adjust-add-component = 形状を追加
adjust-mask-adjustments = マスクの補正
adjust-sharpness = シャープさ
tip-adjust-sharpness = マスクが選択した部分をシャープに（上げる）、または柔らかく（下げる）します。
adjust-noise = ノイズ
tip-adjust-noise = マスクが選択した部分のノイズを減らします（上げる）。
adjust-feather = ぼかし
tip-adjust-feather = 楕円が縁で消えていく柔らかさ。
adjust-angle = 角度
tip-adjust-angle = 楕円の回転（度）。
adjust-luminance-low = 最も暗い
tip-adjust-luminance-low = 完全に選択される最も暗いトーン（段数）。0 は白より 8 段暗く、1 は白です。
adjust-luminance-high = 最も明るい
tip-adjust-luminance-high = 完全に選択される最も明るいトーン。1 ではそれより明るいものもすべて。
adjust-low-feather = 下側のぼかし
tip-adjust-low-feather = 最も暗いトーンより下で、選択が消えていく幅。
adjust-high-feather = 上側のぼかし
tip-adjust-high-feather = 最も明るいトーンより上で、選択が消えていく幅。
adjust-depth-from = 開始
tip-adjust-depth-from = 範囲の始まり。0 はスタックの最初のコマ、1 は最後のコマです。
adjust-depth-to = 終了
tip-adjust-depth-to = 範囲の終わり。
tip-adjust-depth-feather = 範囲の外で、選択が消えていく幅。
adjust-refine-color = 許容度
tip-adjust-refine-color = 高いほど、サンプルにとても近い色だけを選択します。
adjust-color-samples = サンプルした色：{ $count }
adjust-clear-samples = サンプルを消去
adjust-brush-strokes = ストローク：{ $count }
adjust-linear-hint = 画像の 2 つのハンドルをドラッグします。1 つ目で効果が最大、2 つ目でなくなります。
adjust-brush = ブラシ
adjust-brush-size = サイズ
tip-adjust-brush-size = ブラシの半径（画像の長辺に対する割合）。
tip-adjust-brush-feather = ブラシの縁が消えていく柔らかさ。
adjust-brush-flow = 流量
tip-adjust-brush-flow = 1 回のタッチで加わる量。
adjust-erase = 消去
tip-adjust-erase = 前のストロークで描いたものを取り除きます。
adjust-brush-hint = 画像の上をドラッグしてマスクを描きます。
adjust-pick-color = 色を選択
adjust-picking = 画像をクリック…
tip-adjust-pick-color = 画像をクリックすると、その場所の色をカラー範囲に加えます。
adjust-map-depth = 深度を調べる
tip-adjust-map-depth = 各点でどのコマにピントが合っていたかを一度測り、深度範囲に使います。
adjust-mapping-depth = スタックの深度を測定しています…

## What the engine says (locales/en-US/engine.ftl): commands' titles and summaries

command-adjust-addMask-title = マスクを追加
command-adjust-addMask-summary = 合成結果のマスクの一番上にマスクを追加します（取り消し 1 回分）。
command-adjust-close-title = 補正を閉じる
command-adjust-close-summary = 補正用に開いている合成結果を閉じます。
command-adjust-crop-title = 切り抜きと角度補正
command-adjust-crop-summary = 合成結果を切り抜くか、角度を付けて傾きを補正します（取り消し 1 回分）。
command-adjust-describe-title = AI 説明で選択
command-adjust-describe-summary = 補正用に開いている合成結果の中で、説明が指すものすべてを AI モデルでマスクに選択します（取り消し 1 回分）。
command-adjust-get-title = 補正
command-adjust-get-summary = 合成結果の補正：画像全体の補正とマスクの補正。
command-adjust-mapDepth-title = スタックの深度を調べる
command-adjust-mapDepth-summary = 補正用に開いている合成結果の深度を、コマのピントから測り、深度マスクに使います。
command-adjust-mirror-title = 反転
command-adjust-mirror-summary = 合成結果を左右または上下に反転します（取り消し 1 回分）。
command-adjust-model-title = AI モデル
command-adjust-model-summary = AI による選択に必要な Meta の SAM 3 モデルがインストールされているか、どこにあるか。
command-adjust-moveMask-title = マスクを移動
command-adjust-moveMask-summary = 合成結果のマスクの 1 つを、並び順の別の位置に移します（取り消し 1 回分）。
command-adjust-open-title = 補正用に開く
command-adjust-open-summary = 合成結果を補正用に開き、`adjust.preview` で補正を表示できるようにします。
command-adjust-preview-title = 補正のプレビュー
command-adjust-preview-summary = 補正用に開いている合成結果を補正付きで、表示に合うよう縮小して描画します。
command-adjust-removeMask-title = マスクを削除
command-adjust-removeMask-summary = 合成結果のマスクの 1 つを削除します（取り消し 1 回分）。
command-adjust-reset-title = 補正をリセット
command-adjust-reset-summary = 合成結果の補正とマスクを削除します（取り消し 1 回分）。
command-adjust-rotate-title = 回転
command-adjust-rotate-summary = 合成結果を 90° 単位で回転します（取り消し 1 回分）。
command-adjust-sampleColor-title = 色をサンプル
command-adjust-sampleColor-summary = 補正用に開いている合成結果の 1 点の色。カラー範囲マスク用です。
command-adjust-select-title = AI で選択
command-adjust-select-summary = 補正用に開いている合成結果の物体を、クリックから AI モデルでマスクに選択します（取り消し 1 回分）。
command-adjust-set-title = 補正を設定
command-adjust-set-summary = 合成結果の補正（画像全体とマスク）を置き換えます（取り消し 1 回分）。
command-adjust-setMask-title = マスクを設定
command-adjust-setMask-summary = 合成結果のマスクのうち、同じ ID のものを置き換えます（取り消し 1 回分）。
command-adjust-setModel-title = AI モデルのフォルダーを設定
command-adjust-setModel-summary = SAM 3 のファイルのフォルダーを確認し、AI による選択のために記憶します。
command-adjust-stroke-title = ブラシのストローク
command-adjust-stroke-summary = マスクにブラシのストロークを描きます（取り消し 1 回分）。
command-align-get-title = 位置合わせの設定
command-align-get-summary = スタックの位置合わせ、順序、画角、ピントの設定。
command-align-info-title = 位置合わせ
command-align-info-summary = プロジェクトが持つスタックの位置合わせ：各コマの位置合わせ、処理順、合成結果の画角。
command-align-reset-title = 位置合わせの設定をリセット
command-align-reset-summary = 位置合わせの設定をすべて既定値に戻します。
command-align-run-title = コマを位置合わせ
command-align-run-summary = 有効なコマを位置合わせし、スタックを狭い端から並べます。
command-align-set-title = 位置合わせの設定を変更
command-align-set-summary = スタックの位置合わせ、順序、画角、ピントの設定の一部を変更します。
command-align-setMaster-title = 基準にする
command-align-setMaster-summary = コマを、ほかのコマを合わせる基準コマにするか、スタックに選び直させます。
command-align-sortByScale-title = コマを拡大率で並べ替え
command-align-sortByScale-summary = 有効なコマを拡大率の順に並べ、その順に位置合わせします。
command-annotation-get-title = 注釈レイヤー
command-annotation-get-summary = 合成結果の非破壊の注釈レイヤーを一覧にします。
command-annotation-set-title = 注釈レイヤーを設定
command-annotation-set-summary = 合成結果の注釈レイヤーを置き換えます（取り消し 1 回分）。
command-batch-run-title = 一括処理
command-batch-run-summary = スタックを別々のプロジェクトとして順番に処理し、合成結果を書き出して、CSV の概要を書きます。
command-cache-info-title = キャッシュのサイズ
command-cache-info-summary = キャッシュが使う容量：一時プロジェクト、ディスクに退避したタイル、開いているプロジェクトのキャッシュ。
command-cache-removeAbandoned-title = 放置されたタイルファイルを削除
command-cache-removeAbandoned-summary = クラッシュした処理がタイルフォルダーに残したタイルのフォルダーを削除します。
command-cache-setFolder-title = キャッシュフォルダーを設定
command-cache-setFolder-summary = 一時プロジェクトと退避したタイルを、選んだフォルダーに置きます。
command-cache-setSourceLimit-title = レタッチのソースの上限を設定
command-cache-setSourceLimit-summary = レタッチ用に変形したコマがプロジェクトのキャッシュで使うディスク容量を制限します。
command-calibration-get-title = 校正プロファイル
command-calibration-get-summary = ユーザーの対物レンズと撮影倍率の校正を一覧にします。
command-calibration-set-title = 校正プロファイルを保存
command-calibration-set-summary = ユーザーの校正プロファイルのライブラリーを置き換えます。
command-capture-calculate-title = レールのステップを計算
command-capture-calculate-summary = 回折に基づくレールの物理的な間隔を勧め、センサーのサンプリングを説明します。
command-capture-camera-title = カメラを制御
command-capture-camera-summary = 対応するカメラを、機器用のワーカーで検出、接続、操作します。
command-capture-info-title = 撮影機器
command-capture-info-summary = 接続中の機器、その機能、レンズの相対的なマークを報告します。
command-capture-rail-title = レールを制御
command-capture-rail-summary = シリアルポートを一覧にし、レールを接続、移動、停止します。
command-capture-run-title = 撮影して合成
command-capture-run-summary = レンズまたはレールの連続撮影を監視フォルダーに行いながら、プレビューを合成します。
command-compute-info-title = 計算デバイス
command-compute-info-summary = GPU と CPU のどちらで合成するか、その理由、合成に使えるメモリーの量。
command-compute-set-title = 計算デバイスを設定
command-compute-set-summary = どのデバイスで合成するか、合成に使えるメモリーの量を選びます。
command-compute-test-title = GPU をテスト
command-compute-test-summary = GPU を調べ直し、今すぐ自己テストを実行します。
command-defects-clear-title = 欠陥マスクを削除
command-defects-clear-summary = スタックの欠陥マスクを削除し、どの画素も補修されないようにします。
command-defects-detect-title = ゴミとホットピクセルを検出
command-defects-detect-summary = 有効なコマのゴミとホットピクセルを見つけ、スタックの欠陥マスクにします。
command-defects-export-title = 欠陥マスクを書き出し
command-defects-export-summary = スタックの欠陥マスクを、白地に黒い点の 8 ビット PNG で書き出します。
command-defects-import-title = 欠陥マスクを読み込み
command-defects-import-summary = 白地に黒い点の画像を、スタックの欠陥マスクにします。
command-defects-info-title = 欠陥マスク
command-defects-info-summary = スタックに欠陥マスクがあるか、その出どころ、何を隠すか。
command-develop-get-title = 現像の設定
command-develop-get-summary = スタックの RAW コマの現像設定と、それがどう決まったか。
command-develop-reset-title = 現像の設定をリセット
command-develop-reset-summary = 現像の設定をすべて既定値に戻します。
command-develop-set-title = 現像の設定を変更
command-develop-set-summary = スタックの RAW コマの現像設定の一部を変更します。
command-edit-history-title = 取り消しの履歴
command-edit-history-summary = 取り消しとやり直しで何が起こるか、プロジェクトに未保存の変更があるかを一覧にします。
command-edit-redo-title = やり直し
command-edit-redo-summary = 最後に取り消した変更をやり直します。
command-edit-undo-title = 取り消し
command-edit-undo-summary = プロジェクトへの最後の変更を取り消します。
command-export-estimate-title = 書き出しサイズを見積もる
command-export-estimate-summary = 合成結果の書き出しで書かれるおよそのバイト数とファイル数。
command-export-get-title = 書き出し設定
command-export-get-summary = プロジェクトの出力設定：形式、ビット深度、プロファイル、メタデータ、ファイル名、追加ファイル。
command-export-measure-title = 書き出しの圧縮を測定
command-export-measure-summary = 書き出し設定で合成結果がどれだけ圧縮されるかを測ります。
command-export-reproduce-title = 書き出しを再現
command-export-reproduce-summary = サイドカーファイルと元の入力ファイルから書き出しを計算し直します。
command-export-reset-title = 書き出し設定をリセット
command-export-reset-summary = 出力設定をすべて既定値に戻します。
command-export-run-title = 合成結果を書き出し
command-export-run-summary = 出力設定で合成結果をフォルダーに書き出し、追加ファイルを横に置きます。
command-export-set-title = 書き出し設定を変更
command-export-set-summary = プロジェクトの出力設定の一部を変更します。
command-filmstrip-crop-title = フィルムストリップを 100% で切り抜く
command-filmstrip-crop-summary = フィルムストリップ用に、各コマの同じ範囲をフルサイズで位置合わせして切り抜きます。
command-filmstrip-list-title = フィルムストリップ
command-filmstrip-list-summary = 各コマの撮影時のままと位置合わせ後のプレビュー、その印と、見つかった動き。
command-filmstrip-update-title = フィルムストリップを更新
command-filmstrip-update-summary = ないプレビューや古くなったプレビューを作ります。
command-job-cancel-title = ジョブをキャンセル
command-job-cancel-summary = ジョブをキャンセルします。
command-job-list-title = ジョブの一覧
command-job-list-summary = 待機中と実行中のジョブ、続いて最近終わったジョブを、進み具合と結果とともに一覧にします。
command-output-list-title = 合成結果の一覧
command-output-list-summary = 合成結果を古い順に一覧にします：それぞれの作り方、マップ、レタッチレイヤー。
command-output-remove-title = 合成結果を削除
command-output-remove-summary = 合成結果をプロジェクトから削除します。
command-output-rename-title = 合成結果の名前を変更
command-output-rename-summary = 合成結果の名前を変えます。
command-output-render-title = 合成結果を描画
command-output-render-summary = 合成結果を、書き出されるとおりに描画します：表示中のレタッチストロークと補正付きで。
command-output-save-title = 合成結果を保存
command-output-save-summary = 合成結果を、指定した形式、ビット深度、カラープロファイルで画像ファイルに書き出します。
command-parallax-animate-title = 揺れるアニメーションを書き出し
command-parallax-animate-summary = 行ったり来たりを繰り返す視差アニメーションを GIF で書き出します。
command-parallax-mesh-title = 3D メッシュを書き出し
command-parallax-mesh-summary = テクスチャ付きの相対深度のレリーフを GLB または OBJ で書き出します。
command-parallax-preview-title = 3D レリーフを表示
command-parallax-preview-summary = 回転ビューアー用にテクスチャ付きのレリーフを作ります。
command-parallax-stereo-title = 合成ステレオを書き出し
command-parallax-stereo-summary = 平行法または交差法のステレオペア、または赤青アナグリフの PNG を書き出します。
command-preset-apply-title = プリセットを適用
command-preset-apply-summary = ファイルまたは内蔵のプリセットを、プロジェクトの設定の上に適用します。
command-preset-list-title = 内蔵プリセット
command-preset-list-summary = FloraStack に付属するプリセット：それぞれの ID、名前、説明、グループ。
command-preset-read-title = プリセットを読む
command-preset-read-summary = プリセットファイルを読みます：名前、説明、設定。
command-preset-save-title = プリセットを保存
command-preset-save-summary = プロジェクトの設定、またはその一部のグループを、プリセットファイルとして保存します。
command-project-addFrames-title = コマを追加
command-project-addFrames-summary = 画像ファイルとカメラの RAW ファイルをコマ一覧の最後に追加します。
command-project-checkFrames-title = コマを確認
command-project-checkFrames-summary = ファイルが見つからないコマや、追加後にファイルが変わったコマを一覧にします。
command-project-close-title = プロジェクトを閉じる
command-project-close-summary = 開いているプロジェクトを閉じます。
command-project-findOrphans-title = 古い一時プロジェクトを探す
command-project-findOrphans-summary = ゴミ箱へ移せるほど古いか、ディスクの予算を超えている一時プロジェクトを一覧にします。
command-project-findStacks-title = スタックを探す
command-project-findStacks-summary = 続けて撮った複数のスタックを含むファイル群で、各スタックの始まりを見つけます。
command-project-frames-title = コマの一覧
command-project-frames-summary = コマを順に、ファイル、ハッシュ、メタデータの概要とともに一覧にします。
command-project-info-title = プロジェクト情報
command-project-info-summary = 開いているプロジェクトを説明します：名前、フォルダー、コマ、合成結果、取り消しの状態。
command-project-moveFrames-title = コマを移動
command-project-moveFrames-summary = コマをコマ一覧の別の位置に移します。
command-project-new-title = 新規プロジェクト
command-project-new-summary = プロジェクトフォルダーを作って新しいプロジェクトを開き、開いているプロジェクトを閉じます。
command-project-open-title = プロジェクトを開く
command-project-open-summary = プロジェクトフォルダーを開き、開いているプロジェクトを閉じます。
command-project-removeFrames-title = コマを削除
command-project-removeFrames-summary = コマをコマ一覧から削除します。
command-project-rename-title = プロジェクトの名前を変更
command-project-rename-summary = 開いているプロジェクトに名前を付けます。一時プロジェクトは恒久的になります。
command-project-save-title = プロジェクトを保存
command-project-save-summary = 開いているプロジェクトを project.json に保存します。
command-project-saveAs-title = プロジェクトに名前を付けて保存
command-project-saveAs-summary = 開いているプロジェクトを別のフォルダーに保存し、そこで開いたままにします。
command-project-setFramesEnabled-title = コマを有効または無効にする
command-project-setFramesEnabled-summary = コマをスタックに入れるかどうかを選びます。
command-project-trashOrphans-title = 古い一時プロジェクトをゴミ箱へ
command-project-trashOrphans-summary = 放置された一時プロジェクトをゴミ箱へ移します。
command-retouch-addLayer-title = レタッチレイヤーを追加
command-retouch-addLayer-summary = 合成結果のレタッチレイヤーの一番上に空のレイヤーを追加します。
command-retouch-cancelPaint-title = 描画中のストロークをキャンセル
command-retouch-cancelPaint-summary = 描いている途中のストロークを取り消します。
command-retouch-close-title = レタッチを閉じる
command-retouch-close-summary = レタッチ用に開いている合成結果を閉じ、その結果をキャッシュします。
command-retouch-mapFocus-title = 最もシャープなコマを調べる
command-retouch-mapFocus-summary = レタッチ用に開いている合成結果の各点を、その点が最もシャープなコマに対応付けます。
command-retouch-open-title = レタッチ用に開く
command-retouch-open-summary = 合成結果をレタッチ用に、表示中のストロークを描いた状態で開きます。
command-retouch-paint-title = ライブ描画
command-retouch-paint-summary = 描いている途中のストロークの一部を、確定せずに描画します。
command-retouch-removeLayer-title = レタッチレイヤーを削除
command-retouch-removeLayer-summary = レタッチレイヤーとそのストロークを削除します。
command-retouch-repaint-title = ストロークを描き直す
command-retouch-repaint-summary = 表示中のストロークに必要なソースを読み込み、変わった所を描き直します。
command-retouch-setLayerVisible-title = レタッチレイヤーを表示
command-retouch-setLayerVisible-summary = レタッチレイヤーのストロークを表示または非表示にします。
command-retouch-setSource-title = レタッチのソースを設定
command-retouch-setSource-summary = ストロークが描画に使うコマまたは合成結果を選びます。
command-retouch-sharpest-title = 最もシャープなコマ
command-retouch-sharpest-summary = 合成結果の 1 点が最もシャープなコマ。
command-retouch-stroke-title = レタッチのストローク
command-retouch-stroke-summary = レタッチ用に開いている合成結果にストロークを描きます（取り消し 1 回分）。
command-stack-average-title = 加重平均で合成
command-stack-average-summary = 位置合わせしたコマを加重平均で新しい合成結果にまとめます。
command-stack-depthMap-title = 深度マップで合成
command-stack-depthMap-summary = 位置合わせしたコマを深度マップ方式で新しい合成結果にまとめます。
command-stack-get-title = 合成の設定
command-stack-get-summary = 合成方式の設定。
command-stack-preview-title = スタックのプレビュー
command-stack-preview-summary = 位置合わせしたコマを 4 分の 1 のサイズで合成し、手早いプレビューにします。
command-stack-pyramid-title = ピラミッドで合成
command-stack-pyramid-summary = 位置合わせしたコマをピラミッド方式で新しい合成結果にまとめます。
command-stack-reset-title = 合成の設定をリセット
command-stack-reset-summary = 合成の設定をすべて既定値に戻します。
command-stack-set-title = 合成の設定を変更
command-stack-set-summary = 合成方式の設定の一部を変更します。
command-stack-slabbed-title = ブロックに分けて合成
command-stack-slabbed-summary = 位置合わせしたコマを、重なり合うブロックごとにある方式で合成し、そのブロックを別の方式で合成します。
command-stack-threshold-title = コントラストしきい値を表示
command-stack-threshold-summary = スタックのどの部分が深度マップのコントラストしきい値を下回るかを示します。
command-stack-wavelet-title = ウェーブレットで合成
command-stack-wavelet-summary = 位置合わせしたコマをウェーブレット方式で新しい合成結果にまとめます。
command-watch-run-title = 撮影フォルダーを監視
command-watch-run-summary = 書き込みの終わったコマを取り込み、届いたコマを位置合わせし、撮影が止まるまでプレビューを更新します。

## The stages of jobs, beside their progress

stage-aligning-arriving-frames = 届いたコマを位置合わせ中
stage-aligning-frames = コマを位置合わせ中
stage-capturing-frames-and-updating-preview = コマを撮影してプレビューを更新中
stage-checking-frames = コマを確認中
stage-checking-the-model = モデルを確認中
stage-choosing-detail = 細部を選択中
stage-choosing-the-master = 基準コマを選択中
stage-comparing-frames = コマを比較中
stage-compositing = 合成中
stage-cropping-frames = コマを切り抜き中
stage-encoding = エンコード中
stage-finding-dust-and-hot-pixels = ゴミとホットピクセルを検出中
stage-finding-files = ファイルを検索中
stage-finishing = 仕上げ中
stage-listing-files = ファイルを一覧中
stage-loading-the-ai-model = AI モデルを読み込み中
stage-loading-the-source = ソースを読み込み中
stage-loading-the-sources = ソースを読み込み中
stage-making-previews = プレビューを作成中
stage-mapping = 調査中
stage-measuring-compression = 圧縮を測定中
stage-measuring-focus = ピントを測定中
stage-measuring-scales = 拡大率を測定中
stage-ordering-the-stack = スタックを並べ替え中
stage-painting-strokes = ストロークを描画中
stage-preparing-and-publishing-files = ファイルを準備して公開中
stage-processing-stack-queue = スタックの待ち行列を処理中
stage-reading = 読み込み中
stage-reading-frames = コマを読み込み中
stage-reading-the-image = 画像を読み込み中
stage-reading-the-mask = マスクを読み込み中
stage-rendering = 描画中
stage-reproducing-export = 書き出しを再現中
stage-selecting = 選択中
stage-shooting-and-stacking-previews = 撮影してプレビューを合成中
stage-showing-the-threshold = しきい値を表示中
stage-stacking-frames = コマを合成中
stage-stacking-slabs = 各ブロックを合成中
stage-stacking-the-slabs = ブロックどうしを合成中
stage-testing-the-gpu = GPU をテスト中
stage-writing = 書き込み中
stage-writing-the-mask = マスクを書き込み中

## The built-in presets

built-in-insect-macro-name = 昆虫マクロ
built-in-insect-macro-description = 手持ちまたはレールで撮る昆虫などの小さな被写体：すべての位置合わせ補正を基準コマで微調整し、被写体が動いたコマに印を付けます。ピラミッドの細かい細部はハローを防ぐためコマの範囲内に保ちます。カメラの色とメタデータ付きの 16 ビット TIFF。
built-in-product-shot-name = 商品撮影
built-in-product-shot-description = 三脚に据え、管理された光で撮る静止した物：移動と拡大率を補正（フォーカスブリージング）、回転なし、フラッシュごとの明るさをそろえ、すべてのコマが覆う範囲に切り抜きます。きれいな表面のためにピラミッドの最も細かい細部を混ぜます（粒状ノイズ抑制 0.75）。カタログやウェブ向けの sRGB の 16 ビット TIFF。
built-in-landscape-name = 風景
built-in-landscape-description = 三脚で撮る近景から遠景までの場面：フォーカスブリージングと明るさを補正、回転なし。深度マップは混ざり方を滑らかにし、滑らかな空や水面を周りから補うしきい値を使います。編集向けの広色域（ProPhoto）の 16 ビット TIFF。
built-in-microscope-name = 顕微鏡
built-in-microscope-description = コマの間にステージを動かして顕微鏡で撮るスタック：移動と明るさを補正（ランプのちらつき）、拡大率と回転はなし。センサーのゴミを検出して消し、すべてのコマが覆う範囲に切り抜きます。ノイズを抑えるためにピラミッドの最も細かい細部を混ぜます（粒状ノイズ抑制 0.75）。16 ビット TIFF。

## What introduces an error, before its details in English; $command is the title of the command it stopped

error-unknown-command = 「{ $command }」というコマンドはありません。
error-params = 「{ $command }」はこの設定では動作できません。
error-unavailable = 「{ $command }」は今は実行できません。
error-conflict = 「{ $command }」は実行中のジョブを待つ必要があります。
error-not-found = 「{ $command }」に必要なものがありません。
error-forbidden = 「{ $command }」はこの接続では許可されていません。
error-cancelled = 「{ $command }」はキャンセルされました。
error-project = プロジェクトを読み込み、変更、保存できませんでした。
error-frame = 使用できないコマがあります。
error-codec = 画像ファイルを読み込みまたは書き込みできませんでした。
error-raw = RAW ファイルを読み込めませんでした。
error-align = コマを位置合わせできませんでした。
error-stack = コマを合成できませんでした。
error-retouch = ストロークを描画できませんでした。
error-adjust = 補正を適用できませんでした。
error-internal = 「{ $command }」はプログラムの誤りのために失敗しました。
error-view = 画像を表示できません。
