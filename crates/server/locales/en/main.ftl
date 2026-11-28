# Messages the pagetray server returns to callers (English). Keys are `<where>-<what>`. Japanese lives in ../ja/main.ftl
# (same keys and the same variable names; a test checks both). Wording follows callboard's glossary (its docs/src/ui.md).

## Guard layer (src/guard.rs)

guard-host = Only Host 127.0.0.1 or localhost is accepted
guard-origin = Pages in the browser cannot write
guard-timeout-seconds = Took too long ({ $n } s). Wait a moment and send again
guard-timeout-ms = Took too long ({ $n } ms). Wait a moment and send again
guard-too-large = The body is too large (up to { $mib } MiB)
guard-unreadable-body = Cannot read the body

## Hand-written routes (src/hand.rs)

logs-missing = There is no log directory

## Errors common to every operation (src/errors.rs)

internal = pagetray failed internally (see the log)
busy = Busy. Wait a moment and send again

## Put arguments (shared by pages, files and messages; src/pages.rs) and the project, key and number of a route (src/marks.rs, remove.rs, files.rs, messages.rs)

project-reserved = project cannot be ., .. or api
project-dots = project cannot be . or ..
key-dots = key cannot be . or ..
id-dots = id cannot be . or ..
n-positive = n must be a number of 1 or more
actor-pair = Give both actorIssuer and actorRef (the sender), or neither
time-milliseconds = { $name } must not be finer than milliseconds
time-range = { $name } must be a time between year 0001 and year 9999

## Senders (src/pages.rs, castlist.rs). One message per reason castlist cannot be asked, because word order differs between languages

# roster (another repository) recognises the Japanese text of this message by its beginning (UNREGISTERED in roster's
# cli/src/commands/store.ts; roster always sends Accept-Language: ja). Do not change the Japanese text.
sender-unregistered = Sender not registered in castlist ({ $ref })
castlist-timeout = Cannot ask castlist (no answer within 1 second). Wait a moment and send again
castlist-unconnected = Cannot ask castlist (cannot connect). Wait a moment and send again
castlist-status = Cannot ask castlist (castlist returned { $status }). Wait a moment and send again
castlist-unreadable = Cannot ask castlist (cannot read the answer). Wait a moment and send again
castlist-shape = Cannot ask castlist (the answer has an unexpected shape). Wait a moment and send again
castlist-missing = Cannot ask castlist (the answer lacks the sender that was asked for). Wait a moment and send again

## Pages (src/pages.rs, list.rs, remove.rs)

conflict-number = That number is already in use
page-not-found = That page does not exist
page-gone = That page was deleted ({ $at })
pages-n-needs-key-kind = When giving n, also give key and kind
pages-on-needs-reply = on must be given together with reply (it filters the reply state by who is waited on)

## Files (src/files.rs). The accepted extensions ({ $taken }) are joined with list-separator

file-not-found = That file does not exist
file-gone = That file was deleted ({ $at })
file-role-required = role is required (it starts with a lowercase letter and has up to 32 lowercase letters, digits and -)
file-extension = That extension is not accepted (accepted: { $taken })
list-separator = {", "}
file-content-type = The Content-Type of .{ $ext } is { $mime }
file-content = The content is not in .{ $ext } format
files-n-needs-key-name = When giving n, also give key and name

## Reply state and review marks (src/marks.rs)

reply-state = state must be waiting or answered
reply-on = on must be one of pm, review, tpm
reply-not-waiting = That page is not waiting for a reply from the party in on (nothing was changed)
review-verdict-kind = A verdict can be written only on a page whose kind is review
review-targets = targets takes up to 100 entries, each a path of a page stored here (/<project>/<key>/<kind>-<n>.html) or an https URL (up to 2048 characters)
review-targets-full = Adding these would put more than 100 targets on one page (nothing was changed)

## Page tokens (src/token.rs). One message per search, because word order differs between languages

token-broken = Cannot read nextToken (pass the nextToken from the previous answer unchanged)
token-other-pages = Cannot read nextToken (it is not a nextToken of the page search)
token-other-files = Cannot read nextToken (it is not a nextToken of the file search)
token-other-messages = Cannot read nextToken (it is not a nextToken of the message search)
token-other-sort = Pass a nextToken from an answer with the same sort

## The binary (src/main.rs). There is no request, so it follows the environment (LC_ALL, then LC_MESSAGES, then LANG)

usage = Usage: pagetray-server (/pagetray-server inside the image; starts from environment variables such as PAGETRAY_DB and PAGETRAY_LISTEN; takes no arguments)
