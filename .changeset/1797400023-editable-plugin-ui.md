---
default: minor
---

Plugin panels can now be editable: Lua and Wasm sidecars declare text and toggle fields plus action buttons, and a Lua `panel_action` (or Wasm program) updates the panel body, returned field values and status/toast messages. Field values are saved in settings.json under `plugin_panel_values` (not secret storage).

<!-- zh-TW -->
外掛面板現在可以編輯：Lua 與 Wasm 側車檔案可宣告文字與開關欄位及動作按鈕，Lua 的 `panel_action`（或 Wasm 程式）可更新面板內文、回傳欄位值與狀態／提示訊息。欄位值會儲存在 settings.json 的 `plugin_panel_values` 中（非密碼存放區）。

<!-- zh-CN -->
插件面板现在可以编辑：Lua 与 Wasm 侧车文件可声明文本和开关字段及操作按钮，Lua 的 `panel_action`（或 Wasm 程序）可更新面板正文、返回字段值与状态／提示消息。字段值保存在 settings.json 的 `plugin_panel_values` 中（不是密钥存储）。

<!-- ja -->
プラグイン パネルが編集可能になりました。Lua と Wasm のサイドカーでテキスト／トグル フィールドとアクション ボタンを宣言でき、Lua の `panel_action`（または Wasm プログラム）がパネル本文、返したフィールド値、ステータス／トースト メッセージを更新します。フィールド値は settings.json の `plugin_panel_values` に保存されます（シークレット ストアではありません）。

<!-- de -->
Plugin-Panels sind jetzt bearbeitbar: Lua- und Wasm-Sidecars deklarieren Text- und Schalterfelder sowie Aktionsschaltflächen, und ein Lua-`panel_action` (oder Wasm-Programm) aktualisiert Paneltext, zurückgegebene Feldwerte und Status-/Toast-Meldungen. Feldwerte werden in settings.json unter `plugin_panel_values` gespeichert (nicht im Geheimnisspeicher).

<!-- es -->
Los paneles de plugins ahora son editables: los sidecars de Lua y Wasm declaran campos de texto y de interruptor y botones de acción, y un `panel_action` de Lua (o programa Wasm) actualiza el cuerpo del panel, los valores de campo devueltos y los mensajes de estado/aviso. Los valores se guardan en settings.json bajo `plugin_panel_values` (no en el almacén de secretos).

<!-- pt-BR -->
Os painéis de plugins agora podem ser editáveis: sidecars Lua e Wasm declaram campos de texto e alternância e botões de ação, e um `panel_action` Lua (ou programa Wasm) atualiza o corpo do painel, os valores de campo retornados e mensagens de status/aviso. Os valores dos campos ficam em settings.json em `plugin_panel_values` (não no armazenamento de segredos).

<!-- ru -->
Панели плагинов теперь можно редактировать: боковые JSON-файлы Lua и Wasm объявляют текстовые поля, переключатели и кнопки действий, а Lua-функция `panel_action` (или программа Wasm) обновляет текст панели, возвращаемые значения полей и сообщения состояния. Значения полей хранятся в settings.json в `plugin_panel_values` (не в хранилище секретов).

<!-- fr -->
Les panneaux de plugins sont désormais modifiables : les fichiers annexes Lua et Wasm déclarent des champs texte et interrupteur ainsi que des boutons d’action, et un `panel_action` Lua (ou programme Wasm) met à jour le corps du panneau, les valeurs de champs renvoyées et les messages d’état/notification. Les valeurs sont enregistrées dans settings.json sous `plugin_panel_values` (pas dans le gestionnaire de secrets).

<!-- ko -->
플러그인 패널을 이제 편집할 수 있습니다. Lua 및 Wasm 사이드카에서 텍스트/토글 필드와 작업 버튼을 선언하고, Lua의 `panel_action`(또는 Wasm 프로그램)이 패널 본문, 반환된 필드 값, 상태/알림 메시지를 갱신합니다. 필드 값은 settings.json의 `plugin_panel_values`에 저장됩니다(비밀 저장소가 아님).
