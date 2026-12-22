# Machine-drafted (AI) from the English source and not yet reviewed by a native speaker.
# Fix anything that reads wrong in Weblate; the notes on each message are in locales/en.

## The apps that use an account, by their short names (Rivet Mail is "Mail")

app-mail = E-mail
app-calendar = Calendário
app-contacts = Contatos
apps-list = { $rest } e { $last }

## The Online Accounts page

section-accounts = Contas
accounts-none = Nenhuma conta ainda. Adicione uma aqui ou em E-mail, Calendário ou Contatos, e todos os apps do Rivet poderão usá-la.
button-remove = Remover…
button-reconnect = Reconectar
button-new-password = Nova senha…
button-add-account = Adicionar conta…
link-help = Ajuda com contas
host-other = Outro
account-line = { $used ->
    [none] Nenhum app usa ainda
   *[some] Usada por { $apps }
}, { $how ->
    [own] entra com seu próprio app
    [rivet] entra com o app do Rivet
   *[password] senha de app
}
said-reconnected = { $user } está conectada de novo.
error-no-email = { $provider } não informou em qual conta você entrou, então ela não foi mantida.
said-added = { $user } adicionada.

## The page's second card: the person's own Google and Microsoft apps (OAuth clients they made)

section-own-apps = Seus próprios apps
button-forget = Esquecer
tip-forget = As contas que entraram com ele continuam funcionando.
own-app-not-set-up = Não configurado
own-apps-hint = Configure um ao adicionar uma conta com "Seu próprio app".

## Removing an account and a new password

remove-title = Remover { $user }?
remove-unused = Nenhum app usa ainda. Nada muda em { $provider }.
remove-used = { $count ->
    [one] { $apps } deixa de usá-la e remove o que guarda dela neste computador.
   *[other] { $apps } deixam de usá-la e removem o que guardam dela neste computador.
} Nada muda em { $provider }.
remove-button = Remover conta
said-removed = { $user } removida.
error-remove = Não foi possível remover { $user }. { $error }
password-title = Nova senha para { $user }
password-save = Salvar senha
field-app-password = Senha de app
said-password-saved = A nova senha de { $user } foi salva.

## The Add Account setup

setup-title = Adicionar uma conta
setup-title-provider = Adicionar uma conta { $provider }
setup-waiting = Termine de entrar no seu navegador.
button-stop = Parar
button-back = Voltar
setup-already = Já neste computador
button-use = Usar
setup-add-another = Adicionar outra
button-other-server = Outro servidor
route-quick = Entrada rápida
route-own = Seu próprio app
route-app-password = Senha de app
hint-app-password = Use uma senha de app do { $provider }, não a sua senha normal.
link-make-app-password = Criar uma senha de app
hint-quick-google = O app do Google do próprio Rivet: limitado a 100 pessoas, e o Google mostra um aviso antes.
hint-quick-microsoft = Seu navegador abre para você entrar com a Microsoft.
field-client-id = ID do cliente
field-client-secret = Segredo do cliente
field-accounts = Contas
hint-own-app = Seu próprio app do { $provider } é configurado uma vez para todos os apps do Rivet.
link-own-app = Como criar um app do { $provider }
hint-two-step = Requer a verificação em duas etapas na sua Conta do Google.
hint-microsoft-browser = Contas da Microsoft entram pelo navegador. O Outlook.com não aceita senhas de apps de e-mail.
hint-google-mail-only = O Google aceita senhas de app só para e-mail.
field-use-for = Usar para
field-address = Endereço
field-server = Servidor
field-user-name = Nome de usuário
field-password = Senha
check-server-settings = Configurações do servidor
field-incoming = Entrada (IMAP)
field-outgoing = Saída (SMTP)
field-port = Porta
security-none = Nenhuma
hint-your-address = Seu endereço
field-calendars = Calendários
hint-optional-dav = Opcional: dav.example.org
name-dav-server = Servidor de calendários e contatos
hint-keyring = A senha fica guardada no seu chaveiro.
button-adding = Adicionando…
button-add = Adicionar conta
button-signing-in = Entrando…
button-sign-in = Entrar
audience-any = Pessoais e de trabalho ou escola
audience-personal = Somente pessoais
audience-work = Somente de trabalho ou escola
