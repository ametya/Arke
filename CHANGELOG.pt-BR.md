# Histórico de alterações

Gerado por `cargo xtask version` a partir dos arquivos em `.changeset/`; a versão em inglês é [CHANGELOG.md](CHANGELOG.md).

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

## 0.12.3 (2026-12-10)

A versão upstream do Arke 0.12.3 da qual este fork partiu. As notas completas estão no [histórico upstream](https://github.com/Koimsurai/Arke/blob/v0.12.3/CHANGELOG.md).
