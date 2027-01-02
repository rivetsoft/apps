# Machine-drafted (AI) from the English source and not yet reviewed by a native speaker.
# Fix anything that reads wrong in Weblate; the notes on each message are in locales/en.

## Command line

help =
    Rivet Terminal: um terminal com abas e painéis divididos, nas cores do seu desktop

    Uso:
      rivet-terminal                    Abrir uma janela com o seu shell
      rivet-terminal -d, --directory DIR
                                        Começar em DIR
      rivet-terminal -e PROGRAM [ARGS...]
                                        Executar PROGRAM no lugar do shell (tudo depois de -e)
      rivet-terminal --separate         Abrir uma janela que não se junta ao Rivet Terminal que já
                                        está em execução (as abas e painéis dela não podem ir para as outras)
      rivet-terminal mcp                Oferecer suas ferramentas a assistentes de IA pela entrada e saída padrão
      rivet-terminal --install-desktop-entry
                                        Adicionar o Rivet Terminal ao lançador de aplicativos (para este usuário)
      rivet-terminal -h, --help         Esta ajuda
      rivet-terminal -V, --version      A versão

    Na janela: Ctrl+Shift+T abre uma aba, Ctrl+Shift+Enter um painel e Ctrl+Shift+P mostra todos os comandos.
cli-added = { $path } adicionado
cli-unknown = opção desconhecida { $option } (veja --help)
error-find-program = não foi possível encontrar este programa: { $error }
error-settings = não foi possível salvar as configurações: { $error }
error-write = não foi possível gravar { $path }: { $error }
error-window = não foi possível abrir a janela: { $error }

## Tabs and panes

term-fallback = Terminal
pane-name = Terminal, painel { $number } de { $total }
program-ended = O programa terminou
a-program = um programa
move-pane = Mover painel
move-pane-tip = Arraste sobre outro painel para trocá-los, ou para fora da janela para movê-lo
select-first = Selecione algum texto primeiro
layout-flash = Disposição: { $name }
new-tab-tip = Nova aba (Ctrl+Shift+T)
layout-tip = Disposição: { $name } (Ctrl+Shift+L para a próxima)
new-pane-tip = Novo painel ao lado deste (Ctrl+Shift+Enter)
drop-to-paste = Solte para colar o caminho
sync-failed = Os ajustes não foram sincronizados.
sync-fix = Preferências…

## Menus

menu-menu = Menu
menu-file = Arquivo
menu-edit = Editar
menu-view = Exibir
menu-help = Ajuda
menu-layout = Disposição
menu-find = Localizar…
menu-usual-size = Tamanho normal
menu-hide-menu-bar = Ocultar barra de menus
menu-show-menu-bar = Mostrar barra de menus
menu-about = Sobre o Rivet Terminal
menu-detach-pane = Desanexar painel
menu-move-pane-to = Mover painel para
menu-detach-tab = Desanexar aba
menu-move-tab-to = Mover aba para

## Find bar

find-hint = Localizar no histórico
find-none = Nada
find-older-tip = Mais antigo (Enter)
find-newer-tip = Mais recente (Shift+Enter)
find-close-tip = Fechar (Esc)

## Questions before closing

close-pane-title = Fechar este painel enquanto { $what } está em execução?
close-pane-line = Ele será encerrado.
close-tab-title = Fechar esta aba enquanto { $what } está em execução?
close-tab-line = Tudo que está em execução nos painéis dela será encerrado.
close-window-title = Fechar esta janela enquanto { $what } está em execução?
close-window-line = Tudo que está em execução nela será encerrado.
quit-title = Sair enquanto { $what } está em execução?
quit-line = Tudo que está em execução na janela será encerrado.
quit-line-all = Tudo que está em execução em todas as janelas será encerrado.

## All Commands and the theme chooser

quick-group-go = Ir
quick-group-layout = Disposição
quick-group-theme = Tema
quick-group-app = App
quick-move-pane-to = Mover painel para { $name }
quick-move-pane-forward = Mover painel para a frente
quick-move-pane-back = Mover painel para trás
quick-copy-on-select = Copiar ao selecionar
quick-color-theme = Tema de cores…
quick-follow-system = Seguir o sistema
quick-light = Claro
quick-dark = Escuro
quick-hint = Executar um comando…
quick-empty = Nenhum comando corresponde
quick-legend = Cima/Baixo escolher   ·   Enter executar   ·   Esc fechar
themes-hint = Escolha um tema de cores para o terminal…
themes-empty = Nenhum tema corresponde
themes-legend = Cima/Baixo prévia   ·   Enter escolher   ·   Esc manter o atual
theme-follow-app = Seguir as cores do app

## Keyboard page

group-tabs-and-panes = Abas e painéis
group-text = Texto
action-next_layout = Próxima disposição
action-zoom_pane = Ampliar painel
action-copy = Copiar
action-paste = Colar
action-find = Localizar no histórico
action-clear_scrollback = Limpar histórico
action-scroll_line_up = Subir uma linha
action-scroll_line_down = Descer uma linha
action-scroll_page_up = Subir uma página
action-scroll_page_down = Descer uma página
action-scroll_top = Ir para o início
action-scroll_bottom = Ir para o fim
action-zoom_in = Texto maior
action-zoom_out = Texto menor
action-zoom_reset = Tamanho de texto normal
action-quick_actions = Todos os comandos
action-color_theme = Tema de cores…
key-open-a-link = Abrir um link
keys-ctrl-click = Ctrl+clique
key-select-a-word-a-line = Selecionar uma palavra / uma linha
keys-double-triple-click = Clique duplo / triplo

## Preferences

prefs-terminal = Terminal
prefs-behavior = Comportamento
prefs-appearance-about = Claro ou escuro, cor de destaque, tamanho do texto e barra de menus
prefs-terminal-about = Cores, fonte e cursor do terminal
prefs-behavior-about = O que roda em uma aba nova, o histórico e o fechamento
prefs-cloud-about = Seu Burrow e o que é sincronizado com ele
prefs-keyboard-about = Clique em uma linha para mudar as teclas
section-window = Janela
menu-bar = Barra de menus
menu-bar-hint = Quando está oculta, os menus vão para o botão de menu. Ctrl+Shift+M a mostra ou oculta.
section-colors = Cores
color-theme = Tema de cores
follow-app-colors = Seguir as cores do app
themes-dark = ESCUROS
themes-light = CLAROS
bold-bright = Texto em negrito nas cores vivas
section-text = Texto
font = Fonte
font-system = Do sistema ({ $name })
size = Tamanho
padding = Espaço ao redor
cursor = Cursor
cursor-block = Bloco
cursor-beam = Barra
cursor-underline = Sublinhado
section-starting = Inicialização
run = Executar
login-shell-hint = Seu shell de login
run-hint = Vazio executa seu shell de login. Novas abas e painéis começam na pasta em que você está.
section-scrollback = Histórico
lines-kept = Linhas mantidas
lines-hint = Para abas e painéis abertos a partir de agora.
section-selecting = Seleção e campainha
copy-on-select = Copiar o texto assim que for selecionado
flash-bell = Piscar o painel na campainha
section-closing = Ao fechar
confirm-close = Perguntar antes de fechar com um programa em execução
confirm-close-hint = Só quando algo além do shell está em execução (um editor, uma compilação, ssh…).
cloud-why = Pareie este computador com o seu Burrow para manter os ajustes do Terminal iguais em todos os computadores.
cloud-settings = Mantém a aparência, as fontes e as teclas do Terminal iguais em todos os computadores pareados.
keys-plain-ctrl = Ctrl com uma letra vai para os programas no terminal, por isso os atalhos do Terminal usam Ctrl+Shift.
about-line = Um terminal com abas e painéis divididos, com o visual dos apps da Rivetsoft.
about-emulation = Emulação de terminal por alacritty_terminal (Apache-2.0).

## AI tools: the Preferences page, and each tool's title and first sentence

prefs-tools-about = O que assistentes de IA podem usar e quando perguntam
tool-list_sessions = Listar terminais abertos
tool-list_sessions-about = Ver os terminais abertos no Rivet Terminal, com o número, a janela, a aba e a pasta de cada um, e o que está rodando nele.
tool-read_output = Ler a saída de um terminal
tool-read_output-about = Ler as últimas linhas de um terminal, incluindo o que já rolou para fora da tela.
tool-run_command = Executar um comando em uma nova aba
tool-run_command-about = Abrir uma nova aba no Rivet Terminal e executar ali um comando no shell da pessoa, onde ela possa ver.
