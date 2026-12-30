---
default: minor
---

Add an FTP server as a network location: browse it, copy files in and out, make folders, rename and delete, with names in UTF-8 or GBK; Arke asks before sending the password and files unencrypted, signs in with a password typed in `ftp://user:password@host` for the session only, and handles servers that need no sign-in or answer oddly about missing items (#1169)

<!-- zh-TW -->
可以把 FTP 伺服器加為網路位置：瀏覽、複製檔案進出、建立資料夾、重新命名與刪除，檔名支援 UTF-8 與 GBK；傳送密碼與檔案前會先詢問，因為連線沒有加密；在 `ftp://帳號:密碼@主機` 輸入的密碼只用於這次登入，不會留在路徑、分頁或瀏覽紀錄中；不需登入或對不存在的項目回應特別的伺服器也能正常使用 (#1169)

<!-- zh-CN -->
可以把 FTP 服务器添加为网络位置：浏览、复制文件进出、新建文件夹、重命名与删除，文件名支持 UTF-8 和 GBK；发送密码和文件前会先询问，因为连接没有加密；在 `ftp://用户名:密码@主机` 中输入的密码只用于本次登录，不会留在路径、标签页或浏览记录里；无需登录或对不存在的项目回应特殊的服务器也能正常使用 (#1169)

<!-- ja -->
FTP サーバーをネットワークの場所として追加できるようになりました。参照、ファイルのコピーイン・コピーアウト、フォルダー作成、名前変更、削除に対応し、ファイル名は UTF-8 と GBK を扱います。暗号化されない接続なので、パスワードとファイルを送信する前に確認します。`ftp://ユーザー:パスワード@ホスト` に入力したパスワードはそのセッションのサインインだけに使われ、パス、タブ、履歴には残りません。サインイン不要なサーバーや、存在しない項目への応答が特殊なサーバーにも対応します (#1169)

<!-- de -->
Ein FTP-Server kann als Netzwerkort hinzugefügt werden: durchsuchen, Dateien hinein- und herauskopieren, Ordner anlegen, umbenennen und löschen, mit Namen in UTF-8 oder GBK; Arke fragt vorher, bevor es das Kennwort und die Dateien unverschlüsselt sendet, meldet sich mit einem in `ftp://benutzer:kennwort@host` eingegebenen Kennwort nur für die Sitzung an und kommt auch mit Servern zurecht, die keine Anmeldung brauchen oder bei fehlenden Einträgen ungewöhnlich antworten (#1169)

<!-- es -->
Se puede añadir un servidor FTP como ubicación de red: explorarlo, copiar archivos dentro y fuera, crear carpetas, cambiar nombres y eliminar, con nombres en UTF-8 o GBK; Arke pregunta antes de enviar la contraseña y los archivos sin cifrar, inicia sesión con una contraseña escrita en `ftp://usuario:contraseña@host` solo para la sesión y admite servidores que no piden inicio de sesión o responden de forma extraña ante elementos que no existen (#1169)

<!-- pt-BR -->
É possível adicionar um servidor FTP como local de rede: navegar, copiar arquivos para dentro e para fora, criar pastas, renomear e excluir, com nomes em UTF-8 ou GBK; o Arke pergunta antes de enviar a senha e os arquivos sem criptografia, entra com uma senha digitada em `ftp://usuário:senha@host` apenas para a sessão e lida com servidores que não exigem login ou respondem de forma estranha a itens que não existem (#1169)

<!-- ru -->
Сервер FTP можно добавить как сетевое расположение: просматривать, копировать файлы туда и обратно, создавать папки, переименовывать и удалять, с именами в UTF-8 или GBK; Arke спрашивает перед отправкой пароля и файлов без шифрования, входит с паролем, введённым в `ftp://пользователь:пароль@хост`, только на время сеанса и корректно работает с серверами, которым не нужен вход или которые необычно отвечают на отсутствующие элементы (#1169)

<!-- fr -->
Un serveur FTP peut être ajouté comme emplacement réseau : parcourir, copier des fichiers dans les deux sens, créer des dossiers, renommer et supprimer, avec des noms en UTF-8 ou GBK ; Arke demande avant d'envoyer le mot de passe et les fichiers sans chiffrement, se connecte avec un mot de passe saisi dans `ftp://utilisateur:motdepasse@hôte` pour la session seulement, et prend en charge les serveurs qui ne demandent pas de connexion ou répondent étrangement pour un élément absent (#1169)

<!-- ko -->
FTP 서버를 네트워크 위치로 추가할 수 있습니다. 탐색, 파일 복사, 폴더 만들기, 이름 바꾸기, 삭제를 지원하며 파일 이름은 UTF-8과 GBK를 처리합니다. 암호화되지 않는 연결이므로 암호와 파일을 보내기 전에 확인합니다. `ftp://사용자:비밀번호@호스트`에 입력한 비밀번호는 이번 세션 로그인에만 사용되며 경로, 탭, 기록에 남지 않습니다. 로그인이 필요 없는 서버나 없는 항목에 특이하게 응답하는 서버도 지원합니다 (#1169)
