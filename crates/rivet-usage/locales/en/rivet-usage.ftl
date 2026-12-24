### What Rivet Shell's AI item says about each AI plan. English is the source.
### Claude, Codex, Grok, OpenRouter, DeepSeek and Hermes Agent are names: keep them.

## Trouble reading a plan

# $service is a name, such as "Claude".
couldnt-reach = Couldn't reach { $service }.
turned-the-login-down = { $service } turned the login down.
asks-to-wait = { $service } asks to wait; trying again soon.
answered-http = { $service } answered HTTP { $code }.
couldnt-read-usage = Couldn't read { $service }'s usage.
showed-no-limits = { $service } showed no limits.
claude-login-expired = Claude's login has expired. Starting Claude Code renews it.
claude-no-usage-yet = No usage yet: send Claude Code a message.
# "claude" is a command: keep it.
claude-sign-in = Sign in by running claude in a terminal.
# $command is a command to type, such as "codex login".
sign-in-with = Sign in with { $command }.
# $key is the name of a setting in a file, such as OPENROUTER_API_KEY.
set-key = Set { $key }.
couldnt-read-openrouter-credits = Couldn't read OpenRouter's credits.
couldnt-read-deepseek-balance = Couldn't read DeepSeek's balance.
install-hermes = Install Hermes Agent.
couldnt-run-hermes = Couldn't run Hermes Agent.
hermes-too-long = Hermes Agent took too long to answer. Trying again in 10 minutes.
couldnt-read-hermes = Couldn't read what Hermes Agent answered.

## What a plan has

# Dollars: "$4.20 left of $10.00".
dollars-left-of = ${ $left } left of ${ $total }
# $balance is one or more amounts, such as "$3.10 · ¥12.00".
balance-left = { $balance } left
# In place of the plan's name when there's no money left on it.
not-enough-balance = Not enough balance
# Hermes Agent's figures cover the last week.
last-7-days = Last 7 days
fact-sessions = Sessions
fact-messages = Messages
fact-tool-calls = Tool calls
fact-tokens = Tokens
fact-active = Active
fact-cost = Cost

## Limits

limit-5-hour = 5-hour
limit-weekly = Weekly
limit-code-review = Code review
limit-billing-period = Billing period
limit-credits = Credits
# $model is a model's name, such as "Opus".
limit-weekly-model = Weekly · { $model }
# A limit's short name beside its figure on the panel, when a plan shows two.
short-5-hour = 5h
short-weekly = wk
short-code-review = rev
short-billing-period = bill
short-credits = cr

## When

# When a limit resets.
until-now = now
in-days = in { $days } days
in-1-day-hours = in 1 day { $hours } h
in-hours-minutes = in { $hours } h { $minutes } min
in-minutes = in { $minutes } min
# When a plan was read.
ago-now = a moment ago
minutes-ago = { $minutes } min ago
hours-ago = { $hours } h ago

## The 'rivet-shell ai' report
# A line of the 'rivet-shell ai' report, after 'Claude Code: '.
report-claude-missing = not found
# After 'Claude Code: ' in the same report.
report-sessions = { $count ->
        [one] 1 session
       *[other] { $count } sessions
    } running
# Added after report-sessions while Claude Code is working.
report-working = working now
# $when is a-moment-ago, 5 min ago, and so on.
report-read = read { $when }
# A limit's figure. $percent is a number with one decimal.
report-used = { $percent }% used
# After report-used. $when is 'in 3 days' or 'now'.
report-resets = resets { $when }
