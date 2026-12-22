# Histórico de alterações

Gerado por `cargo xtask version` a partir dos arquivos em `.changeset/`; a versão em inglês é [CHANGELOG.md](CHANGELOG.md).

## 0.14.1 (2026-12-22)

### Correções

- As pastas que a árvore da barra lateral abre para acompanhar a pasta atual agora permanecem abertas quando você vai para outra pasta, até você fechá-las (#2192)
- O ramo de uma unidade de rede na árvore da barra lateral permanece aberto depois que você sai da unidade (#2193)
- Arquivos colados ou arrastados de outro computador por meio de uma ferramenta de compartilhamento da área de transferência agora avisam a ferramenta que chegaram, como o Explorador de Arquivos faz, para que ela termine de enviá-los; Cancelar interrompe uma colagem que ainda aguarda a ferramenta (#1705)
- A janela de candidatos do método de entrada aparece ao lado do texto digitado em todas as caixas de texto, inclusive na caixa de renomear da lista de arquivos, em vez de no lugar errado ou não aparecer (#2140)
- Digitar chinês com um método de entrada em uma caixa de texto, inclusive a caixa de pesquisa, não vira mais letras simples: o método de entrada permanece ativo enquanto a caixa tem o foco do teclado (D#2075)
- Ao fechar uma janela, seus gráficos, gestos do touchpad e suporte a leitores de tela são liberados enquanto a janela ainda existe, na ordem que o Windows espera — provavelmente o que às vezes deixava o Arke sem responder depois de fechar a última janela; se ainda acontecer, o log mostra em qual etapa parou (#1409)
- Quando uma atualização falha no meio, por exemplo porque um programa de segurança remove a nova versão, o arquivo do programa do Arke não fica mais ausente, o que fazia o Explorador responder a cada pasta com "Classe não registrada" (#2169)
- Depois de fechar as janelas do Arke, os arquivos copiados nele não deixam mais outros programas esperando na área de transferência, o que podia impedir copiar arquivos de uma sessão de Área de Trabalho Remota (#1888)

## 0.14.0 (2026-12-21)

### Novidades

- Na visualização de ícones, um atalho para uma imagem ou vídeo mostra a miniatura do destino com a seta de atalho, como no Explorador de Arquivos (#1660)
- Uma pasta compartilhada pode ser adicionada como local de rede sem letra de unidade: escolha “Nenhuma” como letra, e ela aparece em Rede pelo nome e continua após reiniciar (#1291)
- Configurações › Navegação › Exibição padrão tem um controle deslizante para o tamanho com que os ícones abrem e, em Fotos, para o tamanho das imagens, em pastas que não têm tamanho próprio (#1287, #1737)
- Um clique duplo em uma aba pode fechá-la: ative em Configurações › Guias e janelas › Guias. Abas fixadas nunca fecham assim (#471)

### Correções

- Abrir \\tsclient em uma sessão da Área de Trabalho Remota lista as unidades redirecionadas do seu próprio computador em vez de falhar com “O endereço de rede é inválido” (#1804)
- Uma aba em uma unidade ou compartilhamento de rede mostra o ícone da unidade em vez de uma pasta, assim como os locais recentes da barra de endereço e os menus Voltar e Avançar
- Ao compactar arquivos com o mesmo nome e extensões diferentes, como `trip.docx` e `trip.pdf`, o zip recebe o nome deles em vez do nome da pasta
- Enquanto uma caixa de diálogo está aberta sobre um painel (nomes já usados, uma confirmação), as teclas do painel como Ctrl+L, F5 ou Ctrl+V não chegam mais ao painel atrás dela
- Um link simbólico para um arquivo mostra o ícone ou a miniatura do destino com a seta de atalho, em vez de uma página em branco (#1854)
- No Windows 11, “Alterar…” em Propriedades volta a listar os aplicativos em vez de apenas indicar Configurações (#1865)
- No Windows 10, ao escolher um aplicativo para abrir um arquivo é oferecido “Usar sempre este aplicativo” (#1004), e “Alterar…” em Propriedades lista os aplicativos em vez de indicar Configurações (#1019)
- Uma atualização não traz de volta um atalho da área de trabalho ou do menu Iniciar que você excluiu ou moveu (#1712)
- As abas mostram o ícone personalizado de uma pasta, assim como os favoritos na barra lateral (#1176)
- Copiar um arquivo de 256 MB ou mais para uma unidade redirecionada pela Área de Trabalho Remota funciona em vez de falhar com “O parâmetro está incorreto” (#1804)
- A seta de atalho tem a mesma aparência em todos os itens: na miniatura de uma imagem e em links simbólicos agora também é a seta azul do Windows, como nos atalhos ao lado
- Em um Windows sem o componente de PDF, a pré-visualização de PDF informa isso em vez de dizer que o arquivo pode estar protegido ou danificado, e as miniaturas de PDF param de solicitá-lo (#1729)
- Uma pasta fixada em Acesso rápido em “Mostrar mais opções” aparece na barra lateral na hora, sem precisar ativar a janela novamente (#1735)
- A lista de histórico da barra de endereço agora mostra as últimas pastas de um caminho longo e omite o meio, para distinguir locais que começam igual; o caminho completo fica na dica (#1724)
- Os itens selecionados se destacam mais no tema escuro (#1308)
- Ao mudar uma pasta para Fotos ou Ícones, é usado o tamanho padrão em Configurações › Navegação, a menos que a pasta tenha um tamanho próprio (#1737)
- O relatório de problemas também oculta os nomes em um segundo caminho na mesma linha do log (#1646)
- Abrir a Página Inicial em um lado de uma aba dividida ocupa apenas esse lado, e a pasta do outro lado continua visível (#1031)
- Em uma aba dividida, a Página Inicial na barra lateral abre no lado em que você está mesmo quando o outro lado já mostra a Página Inicial (#1031)
- Fechar uma divisão criada arrastando uma aba sobre outra devolve as duas abas, cada uma com sua fixação e seu nome; uma divisão feita com o botão continua mantendo apenas o lado em uso (#1300)
- Abrir a Página Inicial a partir de uma aba fixada abre uma aba própria, como acontece com uma pasta, e a aba fixada continua mostrando sua pasta (#1558)
- A dica da barra de status para “Mostrar itens ocultos” informa a tecla que você atribuiu a “Mostrar itens ocultos” e a omite quando você a removeu (#1778)
- Com “Expandir para a pasta aberta” ativado, a árvore em Este Computador agora se abre até a pasta atual mesmo quando ela também é um favorito, e o favorito continua sendo a linha marcada (#1486)
- Excluir ou mover uma pasta grande é mais rápido: o tamanho dela não é mais recalculado repetidamente enquanto ela se esvazia
- Uma pasta aberta pelo menu Iniciar vem para a frente; o menu Iniciar não fica mais aberto sobre o Arke (#1824)
- Manter a barra de espaço pressionada não abre e fecha mais a Visualização rápida repetidamente: só o pressionar em si faz isso (#1801)
- Na visualização dividida, Ctrl+roda e o gesto de pinça sobre a parte da Visualização rápida que fica sobre o outro lado agora dão zoom na pré-visualização, não na lista de arquivos do outro lado atrás dela (#1802)
- Pastas com dezenas de milhares de itens abrem mais rápido
- Arquivos arrastados de um programa que os lista como arquivos mas nega tê-los, como o WinSCP, agora são soltos na pasta em vez de o arraste ser recusado (#699)
- Em Configurações, uma lista suspensa curta mostra todas as opções de uma vez em vez de esconder a última atrás de uma rolagem
- Pressionar Enter em uma linha acinzentada do menu de contexto mantém o menu aberto em vez de fechá-lo, como faz um clique (#1431)

## 0.13.2 (2026-12-18)

### Correções

- “Relatar um problema” agora abre as issues do Arke+ no GitHub, e os links de feedback, os metadados dos pacotes e o aviso de administrador apontam para este fork.
- Linux: o instalador baixa as versões do Arke+ e explica que `--package` não está disponível porque o Arke+ ainda não tem repositório de pacotes.
- Linux: em Configurações › Atualizações, um pacote instalado de um arquivo de versão agora explica que o Arke+ ainda não tem repositório de pacotes e aponta para a página de versões.

## 0.13.1 (2026-12-17)

### Correções

- Com o painel de visualização aberto, as setas Para cima e Para baixo na Visualização rápida sobre ícones movem pelas linhas visíveis, e não pela disposição mais larga sem o painel (#1483)
- Se o instalador ARM64 for iniciado em um PC x64, ele diz qual instalador baixar em vez de afirmar que o Windows não é compatível (#1507)
- Quando os nomes já estão em uso, pressionar Substituir todos, Manter ambos ou Ignorar todos move o foco do teclado para Continuar, para que Enter inicie a cópia em vez de escolher de novo
- Com um menu de contexto aberto, Delete e Shift+Delete não excluem mais os arquivos selecionados, como no Explorador de Arquivos; Excluir no próprio menu (D ou o botão) continua funcionando (#845)
- Iniciar o Arke em uma unidade a partir de um script do PowerShell (`Start-Process arke '"D:\"'`) abre a unidade em vez de uma página de erro
- “Enviar para” sempre copia, como no Explorador de Arquivos: arquivos enviados para um atalho de pasta na mesma unidade ou compartilhamento de rede eram movidos para lá
- Desativar “Exibir” nas configurações do menu de contexto agora também oculta “Ordenar por” no menu de contexto da pasta (#1372)
- Um disco USB conectado enquanto o Arke está em execução agora recebe miniaturas sem reiniciar o Arke (#1380)
- Ao excluir arquivos grandes demais para a Lixeira em unidades como o Google Drive, o Arke agora pergunta se devem ser excluídos permanentemente, como no Explorador de Arquivos, em vez de parar em “Ocorreu um erro desconhecido” (#1132)
- As miniaturas na visualização de fotos não somem mais nem ficam em branco depois de rolar (#1638)
- Depois de excluir vários itens, o item logo depois deles é selecionado, e não um mais abaixo na lista (#1587)
- Um arquivo grande arrastado de um programa de arquivos compactados chega inteiro a outra unidade: o Arke espera o programa terminar de extrair em vez de mover o que já está lá (#1656)
- Abrir uma janela no momento em que o Arke se atualiza em segundo plano não faz mais você esperar alguns segundos
- Uma aba fixada na barra de abas agora mostra o nome inteiro enquanto houver espaço, com o alfinete logo ao lado, em vez de cortar nomes em uma largura fixa (#1513)
- Abrir uma pasta a partir da Página Inicial, como a unidade C:, não seleciona mais a pasta do usuário dentro dela (#1506)
- Clicar em Desfazer ou Fechar no aviso no canto inferior direito não clica mais também na barra de rolagem ou na lista embaixo
- Uma linha muito longa na visualização de texto de um arquivo UTF-16 não é mais cortada no meio de um emoji, o que mostrava um caractere de substituição (#1573)
- Um endereço web digitado ou colado na barra de endereço abre no navegador padrão, em vez de um erro sobre um item com esse nome. Endereços de um servidor WebDAV salvo ainda abrem no Arke; digite um novo com davs:// (#1627)
- Ctrl+Enter com várias pastas selecionadas abre cada uma em uma nova aba, até oito de uma vez, em vez de apenas uma
- Colar uma pasta dentro dela mesma ou em uma pasta dentro dela é recusado antes de mover ou copiar qualquer coisa, e o Arke explica o motivo
- Depois de abrir um espaço de trabalho salvo, um Ctrl+Shift+T traz de volta todas as abas substituídas, por mais que fossem
- Ctrl+Z e Ctrl+Y também desfazem e refazem operações de arquivo na Página Inicial, na página da Lixeira e na barra lateral
- O menu de contexto não se fecha mais sozinho quando uma extensão de menu de um programa assume o foco por um instante (#1707)
- Pastas na nuvem que contêm arquivos somente online agora mostram a marca de nuvem, como no Explorador de Arquivos, em vez da marca de verificação de uma pasta toda neste PC
- Alt+Enter não abre mais uma janela de Propriedades para itens em um servidor SFTP ou WebDAV, que percorria pastas e baixava imagens por lá; o menu nunca ofereceu isso
- Ctrl+N em uma pasta de um servidor SFTP ou WebDAV abre uma nova janela como o menu faz para uma pasta de servidor, sem tentar abrir essa pasta nela
- Com dois painéis na mesma pasta de um servidor SFTP ou WebDAV, uma alteração feita em um painel agora aparece no outro também
- No Linux, o ícone do Arke aparece no dock logo após instalá-lo com `install.sh` (#1704)
- No Linux, um link simbólico para uma pasta é exibido, ordenado e aberto como uma pasta (#1703)
- O atalho para buscar neste PC a partir de qualquer programa agora pode ser gravado com Alt e Shift mais uma tecla de pontuação, como Alt+Shift+. (#1688)
- Um nome que começa com um hífen e é cortado em uma coluna estreita mantém o hífen, em vez de mostrar apenas as reticências (#1345)

## 0.13.0 (2026-12-13)

### Novidades

- O Arke roda no Linux como prévia em candidatos a versão: X11 e Wayland, um tar.gz que instala por usuário com install.sh e se atualiza sozinho, e pacotes .deb, .rpm e Arch.
- Linux: o serviço em segundo plano da busca do computador inteiro (Configurações › Busca › Atualização ao vivo) chega ao Linux: ele acompanha cada disco local como um todo desde a inicialização, incluindo subvolumes btrfs, então mudanças feitas com o Arke fechado são encontradas ao abrir, sem percorrer o disco de novo; cada usuário só ouve falar das pastas que pode abrir. No NixOS, o módulo do flake do Arke o ativa (programs.arke.searchService).
- Encontre arquivos duplicados no menu de contexto de uma pasta ou do fundo dela: os arquivos são comparados por tamanho, depois pelos primeiros 64 KiB e então por SHA-256, com as cópias agrupadas por conteúdo em uma janela própria somente leitura; nada é excluído nela.
- A coluna Tamanho desenha uma pequena barra sob o tamanho de cada arquivo e pasta, proporcional ao maior item em exibição.
- Tags de cor: marque arquivos e pastas no menu de contexto com uma de sete cores; a cor acompanha o item entre pastas e sessões, aparece como um ponto ao lado do nome, e cada cor em uso ganha uma pasta inteligente na barra lateral com tudo marcado com ela.
- Plugins: scripts Lua na pasta de plugins adicionam comandos ao menu de contexto e podem declarar painéis somente leitura; scripts `.wasm` rodam em um interpretador embutido sem instalar wasmtime; Configurações › Plugins mostra o que carregou e o que falhou.
- Pastas do Dropbox e do Google Drive são encontradas neste PC (incluindo My Drive e Shared drives de um Google Drive montado) e listadas na barra lateral; os arquivos mostram o selo do provedor, e “Copiar link na nuvem” executa o comando do próprio provedor no menu de contexto do Windows.
- Salve uma busca no painel de opções para este PC ou para o escopo de uma pasta: ela aparece em Buscas salvas nos Favoritos, reabre nesse escopo e pode ser renomeada na própria linha com F2 ou Renomear.
- Treemap… no menu de contexto de uma pasta ou do fundo mostra as pastas e arquivos diretamente dentro dela como blocos proporcionais; clicar em uma pasta entra nela e Acima volta.

### Correções

- Uma janela nova ou restaurada não abre mais exatamente sobre uma janela aberta: ela desce e se desloca para a direita.
- Na primeira execução iniciada em uma pasta, a página de boas-vindas abre em uma aba ao lado dela em vez de substituí-la.
- Arquivos sem extensão são pré-visualizados pelo conteúdo: imagens, PDFs, vídeos, som, scripts e texto.
- As miniaturas de fotos aparecem mais cedo: são feitas a partir da prévia embutida e, em discos rígidos, as grandes mostram essa prévia enquanto a foto é lida.
- Criar o índice de busca em um disco rígido é mais rápido (cerca de um terço menos em uma árvore de pastas grande).
- Excluir para uma Lixeira com muitos itens não fica mais em “Preparando…” enquanto a Lixeira é contada.
- Linux: a coluna Permissões mostra as permissões de cada item como `ls -l` (rwxr-xr-x) e ordena por elas; os pacotes informam o Arke às centrais de software (AppStream), e um Arke instalado com Nix deixa as atualizações para o Nix.
- Linux: os pacotes .deb, .rpm e Arch do Arke são atualizados pelo gerenciador de pacotes a partir dos repositórios assinados do Arke (`install.sh --package` configura isso), e Configurações › Atualizações explica como adicioná-los quando faltam. Também há um flake oficial do Nix, a origem da instalação nos relatórios de problemas e links do Arke (notas, código-fonte, relatar problema) que abrem no navegador.
- Linux: a busca do computador inteiro continua acompanhando mudanças em discos com mais pastas do que o sistema permite monitorar: monitora o máximo possível, avisa que o restante é atualizado diariamente e não percorre o disco inteiro repetidamente.
- O fork do Arke agora se chama Arke+. As versões para Windows podem usar assinatura Authenticode quando um certificado confiável estiver configurado; pastas do Dropbox registradas no Windows Cloud Files podem mostrar o estado de sincronização nativo.
- Rolar pastas grandes ficou um pouco mais rápido: sem tags, as linhas não normalizam mais caminhos, e as raízes de nuvem configuradas são normalizadas uma vez em vez de por linha (montagem de linha no teste de 100.000 itens: 0,15 ms → 0,14 ms; ritmo dos quadros inalterado).
- “Abrir pastas no Arke” é verificado a cada cinco minutos enquanto o Arke está em execução, e o registro de pastas é reparado se uma atualização do Windows ou uma política o alterou.
- Os avisos de atualização agora usam o nome Arke+, e os títulos do What's New são traduzidos em todos os idiomas de interface compatíveis.
- Os avisos do painel agora aparecem acima das notas de boas-vindas e de atualização, em vez de ficarem sob elas, e as notas se empilham em um canto. O «Localizar duplicados» informa arquivos de qualquer tamanho não vazio (inclusive uma nota repetida de 52 bytes) e lê para leitores de tela o que é ignorado. A linha do painel mantém «Nova pasta» com uma seleção ativa, uma aba dividida mantém o painel pesquisado contornado e os botões de menu em japonês têm espaço para os rótulos; «Etiqueta», «Plugins» e «Copiar link da nuvem» não mostram mais teclas de acesso numéricas. O botão «Personalizar» da página de boas-vindas funciona com Expandir/Recolher do UI Automation, os interruptores de unidades em Configurações › Pesquisa ficam cinza enquanto a pesquisa do PC está desligada, e `arke.exe --api` lê uma solicitação canalizada sem `-`. A capacidade de uma unidade é lida com a linha por leitores de tela (a dica que cobria o «+» de Rede foi removida), e a barra de status para leitores de tela fica dentro da janela.

## 0.12.3 (2026-12-10)

A versão upstream do Arke 0.12.3 da qual este fork partiu. As notas completas estão no [histórico upstream](https://github.com/Koimsurai/Arke/blob/v0.12.3/CHANGELOG.md).
