---
default: minor
---

Linux: the background service for whole-computer search (Settings › Search › Live updates) comes to Linux: it follows each local disk as a whole from boot on, btrfs subvolumes included, so changes made while Arke is closed are found as soon as it opens, without walking the disk again; each user hears only of folders they can open. On NixOS, the module of Arke's flake turns it on (programs.arke.searchService)

<!-- zh-TW -->
Linux：全電腦搜尋的背景服務（設定 › 搜尋 › 即時更新）也支援 Linux 了：開機後就整顆追蹤每個本機磁碟（包括 btrfs 子卷），Arke 關閉時的變更在開啟時立刻就搜得到，不必重新掃描磁碟；每位使用者只會得知自己能開啟的資料夾裡的變更。NixOS 則由 Arke flake 的模組開啟（programs.arke.searchService）

<!-- zh-CN -->
Linux：全电脑搜索的后台服务（设置 › 搜索 › 实时更新）也支持 Linux 了：开机后就整盘跟踪每个本地磁盘（包括 btrfs 子卷），Arke 关闭时的更改在打开时立刻就能搜到，无需重新扫描磁盘；每位用户只会得知自己能打开的文件夹里的更改。NixOS 则由 Arke flake 的模块开启（programs.arke.searchService）

<!-- ja -->
Linux: 全PC検索のバックグラウンドサービス（設定 › 検索 › ライブ更新）が Linux に登場しました。起動時から各ローカルディスク全体を btrfs サブボリュームも含めて追跡するため、Arke を閉じている間の変更も次回起動時にディスクを再走査せず見つかります。各ユーザーには開けるフォルダーだけが通知されます。NixOS では flake のモジュール（programs.arke.searchService）で有効になります。

<!-- de -->
Linux: Der Hintergrunddienst für die Suche über den ganzen Computer (Einstellungen › Suche › Live-Aktualisierung) kommt zu Linux: Er verfolgt jeden lokalen Datenträger ab dem Start als Ganzes, inklusive btrfs-Subvolumes, sodass Änderungen während Arke geschlossen war, beim nächsten Öffnen ohne erneutes Durchsuchen gefunden werden; jeder Benutzer erfährt nur von Ordnern, die er öffnen kann. Unter NixOS aktiviert ihn das Modul von Arkes Flake (programs.arke.searchService).

<!-- es -->
Linux: el servicio en segundo plano para la búsqueda de todo el equipo (Ajustes › Búsqueda › Actualización en vivo) llega a Linux: sigue cada disco local como un todo desde el arranque, incluidas las subvolúmenes btrfs, así que los cambios hechos con Arke cerrado se encuentran al abrirlo, sin recorrer el disco de nuevo; cada usuario solo conoce las carpetas que puede abrir. En NixOS lo activa el módulo del flake de Arke (programs.arke.searchService).

<!-- pt-BR -->
Linux: o serviço em segundo plano da busca do computador inteiro (Configurações › Busca › Atualização ao vivo) chega ao Linux: ele acompanha cada disco local como um todo desde a inicialização, incluindo subvolumes btrfs, então mudanças feitas com o Arke fechado são encontradas ao abrir, sem percorrer o disco de novo; cada usuário só ouve falar das pastas que pode abrir. No NixOS, o módulo do flake do Arke o ativa (programs.arke.searchService).

<!-- ru -->
Linux: фоновая служба поиска по всему компьютеру (Настройки › Поиск › Живые обновления) пришла в Linux: она отслеживает каждый локальный диск целиком с момента загрузки, включая подтома btrfs, поэтому изменения, сделанные при закрытом Arke, находятся при следующем открытии без повторного обхода диска; каждый пользователь узнаёт только о папках, которые может открыть. В NixOS её включает модуль flake Arke (programs.arke.searchService).

<!-- fr -->
Linux : le service d’arrière-plan de recherche sur tout l’ordinateur (Paramètres › Recherche › Mise à jour en direct) arrive sous Linux : il suit chaque disque local dans son ensemble dès le démarrage, sous-volumes btrfs compris, si bien que les changements faits avec Arke fermé sont trouvés à l’ouverture sans reparcourir le disque ; chaque utilisateur n’entend parler que des dossiers qu’il peut ouvrir. Sous NixOS, le module du flake d’Arke l’active (programs.arke.searchService).

<!-- ko -->
Linux: 전체 컴퓨터 검색의 백그라운드 서비스(설정 › 검색 › 실시간 업데이트)가 Linux에 추가되었습니다. 부팅 시부터 각 로컬 디스크 전체를 btrfs 하위 볼륨까지 추적하므로 Arke가 닫혀 있는 동안의 변경도 다시 열 때 디스크를 다시 순회하지 않고 찾습니다. 각 사용자에게는 열 수 있는 폴더만 알려 줍니다. NixOS에서는 Arke flake의 모듈(programs.arke.searchService)이 이를 켭니다.
