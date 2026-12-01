# Changelog

## Unreleased

- In the Retro style, outlines are a stronger version of the text color, tinted by your colors, instead of gray: bright in dark mode and deep in light mode.
- **Drafts on the server.** What you write goes to your account's Drafts folder a few seconds
  after you stop typing, and again when you close it, so your other computers and your
  provider's web mail see it. Each save replaces the last, so the folder keeps one copy. Drafts
  started in another program show in the Drafts folder, and choosing one opens it to finish: a
  reply opens under its conversation, or in its own window if you chose that, and still answers
  the message it was written for. Sending a draft takes it out of the Drafts folder, and Discard
  asks first, then deletes it there too. Without a connection, drafts are kept on this computer
  and go up at the next check for mail.
- The search field shows a ring in your accent color while you type in it, and Esc clears it.
- **Mail reads better.** Receipts and invitations keep their columns, and newsletters built as
  page layouts read top to bottom. Paragraphs have room between them, lines stay a comfortable
  length, and code keeps its spacing on a tinted background. Buttons in a message are drawn as
  buttons, and pictures keep the size the sender gave them once shown. Signatures are dimmer, and
  the earlier messages quoted at the end of a reply fold behind Show Quoted Text. Mail written
  right to left lines up on the right. The sender's colors and backgrounds are never used, so
  mail made for a white page reads in a dark theme.
- **Open in Browser.** A message's … menu opens it as the sender laid it out, in your web
  browser, with pictures from the internet still held back until Show Images and trackers and
  scripts removed.
- **Replies sit right.** A reply opens under the message it answers, with the end of that message
  still in view. Its text grows as you write, up to about half the window, then scrolls. Closing
  it takes the conversation back to where you were reading. In a narrow window nothing is drawn
  over anything else: the date and buttons of a message move under its sender, and the folders
  and list give up room so the conversation keeps its width.
- **Replies in their own window.** In Preferences, Writing, replies and forwards can open in a
  window of their own instead of under the conversation. Under the conversation is still the
  default, and Pop Out and Pop In work either way.
- **Replying, reworked.** Reply, Reply to All and Forward are on each message, in its … menu
  and when you right-click its header, as well as on the toolbar and with Ctrl+R, Ctrl+Shift+R and
  Ctrl+L. A reply is written under its conversation, with the cursor above the quote and your
  signature, and Pop Out moves it to a window of its own. Reply to All leaves out every address
  of yours and anyone named twice, and goes to the address a message asks replies to go to.
  Subjects get one Re: or Fwd:, never a stack. The quote starts "On <date>, <name> wrote:", and
  mail written in HTML is quoted as text with its link addresses kept. A forward carries the
  attachments and the pictures in the text, under a block saying who it was from and when.
- **Drafts.** What you write is kept as you go and comes back after Mail closes; a reply comes
  back under its conversation. Discard asks first once you've written something.
- **Undo Send.** A message waits 5 seconds after Send, with Undo in the status bar. If the server
  turns it down, it opens again with the reason in plain words. A sent reply shows in its
  conversation at once, and the message it answers is marked as answered.
- The bar along the bottom is the same one Calendar uses. It looks the same.
- **Google accounts in builds from GitHub.** An account signed in to Google keeps working after an
  update installed from GitHub, including an edge build.
- **Pictures from people you've written to.** In Preferences, Reading, pictures from the internet
  can show for people this account has sent mail to, and stay hidden for everyone else until
  Show Images. Ask each time is still the default.
- Long lines in a message wrap in the reading pane. A link that is only a picture stays
  clickable while the picture is hidden.
- In the Retro style, the quick panel, in-app windows and menus have square 4 px corners and ink outlines, like the rest of the desktop.
- Folder unread counts are plain numbers in the muted text color, without a colored pill.
- **Flexible spaces on the toolbar.** Add a Flexible Space in Preferences, Toolbar, to push the
  buttons after it to the right; with more than one, they share the room equally. The search
  field is an ordinary item you can place anywhere. A toolbar you arranged before keeps its
  look, with a flexible space after the search field.
- **First version, early alpha.** Add an account with Google or Microsoft (signing in in the
  browser) or any IMAP and SMTP server with a password; the servers of common providers are
  found from the address. Read mail as conversations, with replies from Sent shown in place, and
  write, reply, reply to all and forward, with attachments. Archive, delete, star and mark as
  read or unread, here at once and on the server at the next sync, offline included. Search
  covers the mail kept on this computer. New mail shows as a notification, and comes in as it
  arrives on servers that can say so.
- Pictures from the internet stay hidden until you choose **Show Images**, and tracking pixels
  are removed, so a sender can't tell you opened a message. Links lose their `utm_` tracking
  parameters.
- **On Rivet Shell's panel.** Turn on the Mail plugin in Rivet Shell's Settings, Plugins: the
  panel shows how many messages in your inboxes are unread, and its menu lists the newest. In
  the launcher, `@mail` finds a message by its subject or sender and opens its conversation here,
  and Write a Message starts a new one. New mail is brought down while the window is closed too.
- In the Retro style, messages, the conversation list and the composer are drawn as stickers,
  with ink outlines and hard shadows, and headings sit on tags.
- **A toolbar you can arrange.** Write a Message and Check for New Mail are icon buttons at the
  left. Choose which buttons the toolbar has and their order in Preferences, or by right-clicking
  the toolbar, as in Rivet Files.
- Unread conversations have a bar in the accent color along the list's left edge instead of a
  dot, and the search field sits on a raised surface like Rivet Files' location bar. Add Account
  is in the menu.
- **A status bar** along the bottom says what Mail is doing and what went wrong, a line per
  account, with the fix as a button: Sign In Again when Google or Microsoft turns down the
  sign-in, Enter Password when a server turns down the password, and Retry when the server
  can't be reached.
- The conversation list shows each sender's initials in a circle of their color, as beside their
  messages. Turn it off with Show sender pictures in Preferences, Look.
- **Preferences** (in the menu, or Ctrl+,) has Mail's settings on pages. On Accounts, edit an
  account's name, signature and servers, change its password or sign in again. Choose whether
  pictures from the internet show without asking, when a conversation is marked as read, and
  whether messages are grouped into conversations. Pick the account new messages are written
  from, and whether replies quote and get your signature. Turn notifications off for one
  account, and set the style, colors, text size and a compact conversation list. The toolbar is
  arranged on its own page.
- Not there yet: drafts in the server's Drafts folder, rich text in the composer, accepting invitations and PGP.
