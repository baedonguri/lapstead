import type { Strings } from "./en";
import type { Language } from "./index";

/** The texts that name macOS, its keys or its places. All others are the same on every system. */
type WindowsWords = Pick<
  Strings,
  "systemName" | "snappingHint" | "shortcutHow" | "loginHint" | "loginBlocked" | "openSettings" | "wallpaperOneWay"
> & {
  arrival: Pick<Strings["arrival"], "updateText">;
  arrivalsHint: Pick<Strings["arrivalsHint"], "ask">;
  errors: Pick<
    Strings["errors"],
    "arrangeRefused" | "soundRefused" | "loginRefused" | "shortcutRefused" | "updateBlocked"
  >;
};

/** What the app says on Windows in place of the text by the same name. */
export const windows: Record<Language, WindowsWords> = {
  en: {
    systemName: "Windows",
    snappingHint: "Aligns windows to display edges and other windows. Hold Alt to turn it off temporarily.",
    shortcutHow: "Hold two or more of Ctrl, Alt, Shift and Win and press a letter or number. Esc cancels.",
    loginHint: "Starts next to the clock in the taskbar without opening its window.",
    loginBlocked: "Turned off in Windows Settings. Turn on Lapstead there under Startup.",
    openSettings: "Open Windows Settings",
    wallpaperOneWay:
      "Undo can't bring back the wallpaper you have now. To use it again, choose it in Windows Settings.",
    arrival: { updateText: "You can download it from the settings." },
    arrivalsHint: {
      ask: "A notification asks before restoring the workspace. Notifications must be allowed in Windows.",
    },
    errors: {
      arrangeRefused: "Windows didn't accept that display arrangement.",
      soundRefused: "Windows didn't switch to that sound output.",
      loginRefused: "Windows didn't change the sign-in setting.",
      shortcutRefused:
        "That shortcut can't be used. It needs two or more of Ctrl, Alt, Shift and Win, and neither Windows nor another app may be using it.",
      updateBlocked: "Lapstead can't replace itself on Windows. Download the new version and install it.",
    },
  },
  ko: {
    systemName: "Windows",
    snappingHint: "창을 디스플레이 가장자리와 다른 창에 맞춰 정렬합니다. Alt 키를 누르는 동안에는 꺼집니다.",
    shortcutHow: "Ctrl, Alt, Shift, Win 중 두 개 이상을 누른 채 글자나 숫자 키를 누르세요. Esc를 누르면 취소됩니다.",
    loginHint: "창을 열지 않고 작업 표시줄의 시계 옆에서 실행됩니다.",
    loginBlocked: "Windows 설정에서 꺼져 있습니다. Windows 설정의 시작프로그램에서 Lapstead를 켜세요.",
    openSettings: "Windows 설정 열기",
    wallpaperOneWay: "지금 배경화면은 실행 취소로 되돌릴 수 없습니다. 바꾼 뒤 다시 쓰려면 Windows 설정에서 고르세요.",
    arrival: { updateText: "설정에서 다운로드할 수 있습니다." },
    arrivalsHint: {
      ask: "작업 공간을 복원하기 전에 알림으로 묻습니다. Windows 설정에서 알림을 허용해야 합니다.",
    },
    errors: {
      arrangeRefused: "Windows에서 이 디스플레이 정렬을 적용하지 못했습니다.",
      soundRefused: "Windows에서 소리 출력을 바꾸지 못했습니다.",
      loginRefused: "Windows에서 로그인 설정을 변경하지 못했습니다.",
      shortcutRefused:
        "사용할 수 없는 단축키입니다. Ctrl, Alt, Shift, Win 중 두 개 이상이 필요하고, Windows나 다른 앱이 쓰고 있지 않아야 합니다.",
      updateBlocked: "Windows에서는 Lapstead가 스스로 교체할 수 없습니다. 새 버전을 다운로드해 설치하세요.",
    },
  },
  de: {
    systemName: "Windows",
    snappingHint:
      "Richtet Fenster an den Rändern der Displays und an anderen Fenstern aus. Zum kurzen Ausschalten die Alt-Taste gedrückt halten.",
    shortcutHow:
      "Halte mindestens zwei der Tasten Strg, Alt, Umschalt und Win und drücke einen Buchstaben oder eine Zahl. Esc bricht ab.",
    loginHint: "Startet neben der Uhr in der Taskleiste, ohne ein Fenster zu öffnen.",
    loginBlocked: "In den Windows-Einstellungen ausgeschaltet. Schalte Lapstead dort unter „Autostart“ ein.",
    openSettings: "Windows-Einstellungen öffnen",
    wallpaperOneWay:
      "Das jetzige Hintergrundbild lässt sich nicht durch Widerrufen zurückholen. Wähle es dafür in den Windows-Einstellungen aus.",
    arrival: { updateText: "Du kannst es in den Einstellungen herunterladen." },
    arrivalsHint: {
      ask: "Eine Benachrichtigung fragt vor dem Wiederherstellen. Benachrichtigungen müssen in Windows erlaubt sein.",
    },
    errors: {
      arrangeRefused: "Windows hat diese Anordnung der Displays nicht übernommen.",
      soundRefused: "Windows hat nicht zu dieser Tonausgabe gewechselt.",
      loginRefused: "Windows hat die Einstellung für die Anmeldung nicht geändert.",
      shortcutRefused:
        "Diese Tastenkombination ist nicht möglich. Sie braucht mindestens zwei der Tasten Strg, Alt, Umschalt und Win, und weder Windows noch eine andere App darf sie verwenden.",
      updateBlocked:
        "Unter Windows kann Lapstead sich nicht selbst ersetzen. Lade die neue Version herunter und installiere sie.",
    },
  },
  es: {
    systemName: "Windows",
    snappingHint:
      "Alinea las ventanas con los bordes de las pantallas y con otras ventanas. Mantén pulsada la tecla Alt para desactivarlo un momento.",
    shortcutHow:
      "Mantén pulsadas dos o más de las teclas Ctrl, Alt, Mayús y Win y pulsa una letra o un número. Esc cancela.",
    loginHint: "Se inicia junto al reloj de la barra de tareas sin abrir su ventana.",
    loginBlocked: "Desactivado en Configuración de Windows. Activa Lapstead allí, en Inicio.",
    openSettings: "Abrir Configuración de Windows",
    wallpaperOneWay:
      "Deshacer no puede recuperar el fondo de pantalla actual. Para volver a usarlo, elígelo en Configuración de Windows.",
    arrival: { updateText: "Puedes descargarla desde los ajustes." },
    arrivalsHint: {
      ask: "Una notificación pregunta antes de restaurar. Las notificaciones deben estar permitidas en Windows.",
    },
    errors: {
      arrangeRefused: "Windows no ha aceptado esa disposición de las pantallas.",
      soundRefused: "Windows no ha cambiado a esa salida de sonido.",
      loginRefused: "Windows no ha cambiado el ajuste de inicio de sesión.",
      shortcutRefused:
        "Ese atajo no se puede usar. Necesita dos o más de las teclas Ctrl, Alt, Mayús y Win, y ni Windows ni otra app deben usarlo.",
      updateBlocked: "En Windows, Lapstead no puede reemplazarse a sí mismo. Descarga la nueva versión e instálala.",
    },
  },
  fr: {
    systemName: "Windows",
    snappingHint:
      "Aligne les fenêtres sur les bords des écrans et sur les autres fenêtres. Maintenez la touche Alt pour désactiver temporairement.",
    shortcutHow:
      "Maintenez au moins deux des touches Ctrl, Alt, Maj et Win et appuyez sur une lettre ou un chiffre. Échap annule.",
    loginHint: "Démarre à côté de l’horloge dans la barre des tâches, sans ouvrir de fenêtre.",
    loginBlocked: "Désactivé dans les Paramètres Windows. Activez-y Lapstead sous Démarrage.",
    openSettings: "Ouvrir les Paramètres Windows",
    wallpaperOneWay:
      "Annuler ne peut pas rétablir le fond d’écran actuel. Pour le réutiliser, choisissez-le dans les Paramètres Windows.",
    arrival: { updateText: "Vous pouvez la télécharger depuis les réglages." },
    arrivalsHint: {
      ask: "Une notification demande avant de restaurer. Les notifications doivent être autorisées dans Windows.",
    },
    errors: {
      arrangeRefused: "Windows n’a pas accepté cette disposition des écrans.",
      soundRefused: "Windows n’est pas passé à cette sortie audio.",
      loginRefused: "Windows n’a pas modifié le réglage d’ouverture de session.",
      shortcutRefused:
        "Ce raccourci est inutilisable. Il lui faut au moins deux des touches Ctrl, Alt, Maj et Win, et ni Windows ni une autre app ne doit l’utiliser.",
      updateBlocked:
        "Sous Windows, Lapstead ne peut pas se remplacer lui-même. Téléchargez la nouvelle version et installez-la.",
    },
  },
  it: {
    systemName: "Windows",
    snappingHint:
      "Allinea le finestre ai bordi dei monitor e alle altre finestre. Tieni premuto Alt per disattivarlo temporaneamente.",
    shortcutHow:
      "Tieni premuti almeno due tasti tra Ctrl, Alt, Maiusc e Win e premi una lettera o un numero. Esc annulla.",
    loginHint: "Si avvia accanto all’orologio nella barra delle applicazioni senza aprire la finestra.",
    loginBlocked: "Disattivato nelle Impostazioni di Windows. Attiva lì Lapstead in Avvio.",
    openSettings: "Apri Impostazioni di Windows",
    wallpaperOneWay:
      "Annulla non può ripristinare lo sfondo attuale. Per usarlo di nuovo, sceglilo nelle Impostazioni di Windows.",
    arrival: { updateText: "Puoi scaricarlo dalle impostazioni." },
    arrivalsHint: {
      ask: "Una notifica chiede prima di ripristinare. Le notifiche devono essere consentite in Windows.",
    },
    errors: {
      arrangeRefused: "Windows non ha accettato questa disposizione dei monitor.",
      soundRefused: "Windows non è passato a questa uscita audio.",
      loginRefused: "Windows non ha modificato l’impostazione di accesso.",
      shortcutRefused:
        "Questa scorciatoia non si può usare. Servono almeno due tasti tra Ctrl, Alt, Maiusc e Win e né Windows né un’altra app deve usarla.",
      updateBlocked: "Su Windows Lapstead non può sostituirsi da solo. Scarica la nuova versione e installala.",
    },
  },
  ja: {
    systemName: "Windows",
    snappingHint: "ウインドウをディスプレイの端やほかのウインドウにそろえます。Altキーを押している間はオフになります。",
    shortcutHow:
      "Ctrl、Alt、Shift、Winのうち2つ以上を押しながら、文字か数字のキーを押してください。Escでキャンセルします。",
    loginHint: "ウインドウを開かず、タスクバーの時計の横で起動します。",
    loginBlocked:
      "Windowsの設定でオフになっています。Windowsの設定の「スタートアップ」でLapsteadをオンにしてください。",
    openSettings: "Windowsの設定を開く",
    wallpaperOneWay: "現在の壁紙は「取り消す」では元に戻せません。もう一度使うには、Windowsの設定で選んでください。",
    arrival: { updateText: "設定からダウンロードできます。" },
    arrivalsHint: { ask: "復元する前に通知で確認します。Windowsで通知を許可しておく必要があります。" },
    errors: {
      arrangeRefused: "このディスプレイ配置はWindowsに適用できませんでした。",
      soundRefused: "Windowsのサウンド出力を切り替えられませんでした。",
      loginRefused: "Windowsのサインイン設定を変更できませんでした。",
      shortcutRefused:
        "このショートカットは使えません。Ctrl、Alt、Shift、Winのうち2つ以上が必要で、Windowsやほかのアプリが使っていないものに限ります。",
      updateBlocked:
        "WindowsではLapsteadが自分を置き換えることはできません。新しいバージョンをダウンロードしてインストールしてください。",
    },
  },
  "zh-Hans": {
    systemName: "Windows",
    snappingHint: "将窗口对齐到显示器边缘和其他窗口。按住 Alt 键可暂时关闭。",
    shortcutHow: "按住 Ctrl、Alt、Shift、Win 中的至少两个，再按一个字母或数字键。按 Esc 取消。",
    loginHint: "在任务栏的时钟旁启动，不打开窗口。",
    loginBlocked: "已在 Windows 设置中关闭。请在 Windows 设置的“启动”中打开 Lapstead。",
    openSettings: "打开 Windows 设置",
    wallpaperOneWay: "撤销无法恢复当前的墙纸。如需再次使用，请在 Windows 设置中选择。",
    arrival: { updateText: "可以在设置中下载。" },
    arrivalsHint: { ask: "恢复工作区前会通过通知询问。需要在 Windows 中允许通知。" },
    errors: {
      arrangeRefused: "Windows 未能应用这种显示器排列方式。",
      soundRefused: "Windows 未能切换到该声音输出。",
      loginRefused: "Windows 未能更改登录设置。",
      shortcutRefused:
        "无法使用此快捷键。它需要包含 Ctrl、Alt、Shift、Win 中的至少两个，并且没有被 Windows 或其他应用使用。",
      updateBlocked: "在 Windows 上 Lapstead 无法替换自身。请下载并安装新版本。",
    },
  },
  "zh-Hant": {
    systemName: "Windows",
    snappingHint: "將視窗對齊顯示器邊緣和其他視窗。按住 Alt 鍵可暫時關閉。",
    shortcutHow: "按住 Ctrl、Alt、Shift、Win 中的至少兩個，再按一個字母或數字鍵。按 Esc 取消。",
    loginHint: "在工作列的時鐘旁啟動，不打開視窗。",
    loginBlocked: "已在 Windows 設定中關閉。請在 Windows 設定的「啟動」中打開 Lapstead。",
    openSettings: "打開 Windows 設定",
    wallpaperOneWay: "還原無法恢復目前的背景圖片。如要再次使用，請在 Windows 設定中選擇。",
    arrival: { updateText: "可以在設定中下載。" },
    arrivalsHint: { ask: "恢復工作區前會以通知詢問。需要在 Windows 中允許通知。" },
    errors: {
      arrangeRefused: "Windows 無法套用這種顯示器排列方式。",
      soundRefused: "Windows 無法切換到該聲音輸出。",
      loginRefused: "Windows 無法更改登入設定。",
      shortcutRefused:
        "無法使用此快速鍵。它需要包含 Ctrl、Alt、Shift、Win 中的至少兩個，而且沒有被 Windows 或其他應用程式使用。",
      updateBlocked: "在 Windows 上 Lapstead 無法取代自身。請下載並安裝新版本。",
    },
  },
};
