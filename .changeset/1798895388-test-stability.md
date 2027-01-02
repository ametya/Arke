---
default: patch
---

Thumbnails no longer go missing when the thumbnail helper takes a while to start on a busy machine: it now says when it is ready before the time allowed for a request begins. Automated UI tests are steadier as well: the treemap test waits for the folder scan to finish and the slowest tests are allowed more time, so release checks are more reliable.

<!-- zh-TW -->
即使縮圖輔助程式在繁忙的電腦上需要較長時間啟動，縮圖也不會再消失：現在它會先通知已準備完成，再開始計算請求的可用時間。自動化 UI 測試也更加穩定：Treemap 測試會等待資料夾掃描完成，最慢的測試也獲得更多時間，讓發佈檢查更可靠。

<!-- zh-CN -->
即使缩略图辅助程序在繁忙的计算机上需要较长时间启动，缩略图也不会再消失：现在它会先通知已准备就绪，再开始计算请求的可用时间。自动化 UI 测试也更加稳定：Treemap 测试会等待文件夹扫描完成，最慢的测试也获得更多时间，让发布检查更可靠。

<!-- ja -->
サムネイル ヘルパーの起動に時間がかかる忙しいマシンでも、サムネイルが表示されなくなりません。リクエストに許される時間が始まる前に、準備完了を通知するようになりました。自動化 UI テストもより安定しています。Treemap テストはフォルダーのスキャン完了を待ち、最も遅いテストには余裕を持たせているため、リリース時の検証がより確実になります。

<!-- de -->
Vorschaubilder fehlen nicht mehr, wenn der Vorschaubild-Helfer auf einem ausgelasteten Rechner länger zum Starten braucht: Er meldet jetzt, dass er bereit ist, bevor die für eine Anfrage erlaubte Zeit beginnt. Auch automatisierte UI-Tests sind stabiler: Der Treemap-Test wartet auf das Ende des Ordner-Scans, und die langsamsten Tests erhalten mehr Zeit, sodass Release-Prüfungen zuverlässiger sind.

<!-- es -->
Las miniaturas ya no desaparecen cuando el asistente de miniaturas tarda en iniciarse en un equipo ocupado: ahora indica que está listo antes de que empiece el tiempo permitido para una solicitud. Las pruebas automatizadas de la interfaz también son más estables: la prueba del mapa de árbol espera a que termine el análisis de la carpeta y las pruebas más lentas disponen de más tiempo, por lo que las comprobaciones de versión son más fiables.

<!-- pt-BR -->
As miniaturas não somem mais quando o auxiliar de miniaturas demora para iniciar em uma máquina ocupada: agora ele avisa que está pronto antes de começar o tempo permitido para uma solicitação. Os testes automatizados de interface também estão mais estáveis: o teste do mapa de árvore aguarda o término da verificação da pasta e os testes mais lentos têm mais tempo, tornando as verificações de lançamento mais confiáveis.

<!-- ru -->
Миниатюры больше не пропадают, если помощник миниатюр на загруженной машине запускается долго: теперь он сообщает о готовности до начала времени, отведённого на запрос. Автоматизированные тесты интерфейса тоже стали стабильнее: тест древовидной карты дожидается завершения сканирования папки, а самым медленным тестам даётся больше времени, поэтому проверки релизов стали надёжнее.

<!-- fr -->
Les miniatures ne disparaissent plus lorsque l’assistant de miniatures met du temps à démarrer sur une machine occupée : il signale désormais qu’il est prêt avant que ne commence le temps accordé à une requête. Les tests automatisés de l’interface sont également plus stables : le test de la carte proportionnelle attend la fin de l’analyse du dossier et les tests les plus lents disposent de plus de temps, ce qui rend les vérifications de version plus fiables.

<!-- ko -->
바쁜 컴퓨터에서 썸네일 도우미의 시작이 느려도 썸네일이 사라지지 않습니다. 이제 요청에 허용된 시간이 시작되기 전에 준비되었음을 알립니다. 자동화된 UI 테스트도 더 안정적입니다. 트리맵 테스트는 폴더 스캔이 끝날 때까지 기다리고 가장 느린 테스트에는 더 많은 시간이 주어져 릴리스 검증이 더 안정적입니다.
