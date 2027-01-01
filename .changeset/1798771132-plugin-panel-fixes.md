---
default: patch
---

Plugin panels now move between fields and buttons with Tab and Shift+Tab, keep edits made while an action runs, and clear saved values for fields a plugin no longer has. Runaway Wasm plugins stop instead of hanging, returned panel text is limited to 64 KiB, actions ignore unknown field keys and duplicate fields keep the first entry, and closing a panel prevents a late action from copying to the clipboard.

<!-- zh-TW -->
外掛面板現在可用 Tab 與 Shift+Tab 在欄位和按鈕之間移動，執行動作期間所做的編輯會保留，外掛已不再提供的欄位所儲存的值會被清除。失控的 Wasm 外掛會停止而不再卡住，面板回傳的文字限制為 64 KiB，動作會忽略未知的欄位鍵且重複欄位保留第一個項目，關閉面板後，延遲完成的動作也不會再複製到剪貼簿。

<!-- zh-CN -->
插件面板现在可用 Tab 和 Shift+Tab 在字段和按钮之间移动，执行操作期间所做的编辑会保留，插件已不再提供的字段所保存的值会被清除。失控的 Wasm 插件会停止而不再卡住，面板返回的文本限制为 64 KiB，操作会忽略未知的字段键且重复字段保留第一个条目，关闭面板后，延迟完成的操作也不会再复制到剪贴板。

<!-- ja -->
プラグイン パネルで Tab と Shift+Tab を使ってフィールドとボタンを移動できるようになり、アクション実行中に加えた編集は保持され、プラグインからなくなったフィールドの保存値は消去されます。暴走した Wasm プラグインはハングせず停止し、返されるパネル文字列は 64 KiB に制限され、アクションは未知のフィールド キーを無視し、重複するフィールドは最初の項目を採用します。パネルを閉じた後に遅れて完了したアクションがクリップボードへコピーすることもありません。

<!-- de -->
Plugin-Panels wechseln jetzt mit Tab und Umschalt+Tab zwischen Feldern und Schaltflächen, behalten während einer laufenden Aktion gemachte Änderungen und löschen gespeicherte Werte für Felder, die ein Plugin nicht mehr hat. Entlaufene Wasm-Plugins werden gestoppt statt zu hängen, zurückgegebener Paneltext ist auf 64 KiB begrenzt, Aktionen ignorieren unbekannte Feldschlüssel, bei doppelten Feldern gilt der erste Eintrag, und nach dem Schließen eines Panels kopiert eine verspätet fertige Aktion nicht mehr in die Zwischenablage.

<!-- es -->
Los paneles de plugins ahora se mueven entre campos y botones con Tab y Mayús+Tab, conservan los cambios hechos mientras se ejecuta una acción y borran los valores guardados de campos que un plugin ya no tiene. Los plugins Wasm desbocados se detienen en vez de colgarse, el texto devuelto del panel se limita a 64 KiB, las acciones ignoran claves de campo desconocidas y los campos duplicados conservan la primera entrada, y cerrar un panel impide que una acción tardía copie al portapapeles.

<!-- pt-BR -->
Os painéis de plugins agora se movem entre campos e botões com Tab e Shift+Tab, mantêm edições feitas enquanto uma ação está em execução e apagam valores salvos de campos que o plugin não tem mais. Plugins Wasm descontrolados param em vez de travar, o texto devolvido do painel é limitado a 64 KiB, ações ignoram chaves de campo desconhecidas e campos duplicados mantêm a primeira entrada, e fechar um painel impede que uma ação tardia copie para a área de transferência.

<!-- ru -->
Панели плагинов теперь переключаются между полями и кнопками с помощью Tab и Shift+Tab, сохраняют правки, сделанные во время выполнения действия, и удаляют сохранённые значения полей, которых у плагина больше нет. Зацикленные плагины Wasm останавливаются вместо зависания, возвращаемый текст панели ограничен 64 KiB, действия игнорируют неизвестные ключи полей, при дубликатах полей остаётся первый элемент, а закрытие панели не даёт запоздавшему действию скопировать данные в буфер обмена.

<!-- fr -->
Les panneaux de plugins passent désormais d’un champ ou bouton à l’autre avec Tab et Maj+Tab, conservent les modifications faites pendant l’exécution d’une action et effacent les valeurs enregistrées des champs qu’un plugin n’a plus. Les plugins Wasm en boucle s’arrêtent au lieu de rester bloqués, le texte renvoyé par le panneau est limité à 64 KiB, les actions ignorent les clés de champ inconnues et les champs en double gardent la première entrée, et fermer un panneau empêche une action tardive de copier dans le presse-papiers.

<!-- ko -->
플러그인 패널에서 이제 Tab과 Shift+Tab으로 필드와 버튼 사이를 이동할 수 있고, 작업이 실행되는 동안 편집한 내용은 유지되며, 플러그인에서 사라진 필드의 저장된 값은 삭제됩니다. 폭주하는 Wasm 플러그인은 응답 없이 멈추는 대신 중단되며, 패널이 반환하는 텍스트는 64 KiB로 제한되고, 작업은 알 수 없는 필드 키를 무시하며 중복 필드는 첫 번째 항목을 유지합니다. 패널을 닫으면 늦게 끝난 작업이 클립보드에 복사하지 않습니다.
