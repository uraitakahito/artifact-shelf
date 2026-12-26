# Messages the artifact-shelf server returns to callers (English). Keys are `<where>-<what>`. Japanese lives in ../ja/main.ftl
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
backup-from-page = Backups are not served to pages in the browser

## Errors common to every operation (src/errors.rs)

internal = artifact-shelf failed internally (see the log)
busy = Busy. Wait a moment and send again

## Put arguments (shared by pages and files; src/pages.rs) and the project, key and number of a route (src/marks.rs, remove.rs, files.rs)

project-reserved = project cannot be ., .. or api
project-dots = project cannot be . or ..
key-dots = key cannot be . or ..
n-positive = n must be a number 1 or greater
session-pair = Give both sessionIssuer and sessionRef (the sender), or neither
session-legacy = The old names actorIssuer and actorRef are refused from 2.0.0. Use sessionIssuer and sessionRef
session-filter-legacy = The old name actor is refused from 2.0.0. Use session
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
file-role-required = role is required (must start with a lowercase letter; up to 32 lowercase letters, digits or -)
file-extension = That extension is not accepted (accepted: { $taken })
list-separator = {", "}
file-content-type = The Content-Type of .{ $ext } is { $mime }
file-content = The content is not in .{ $ext } format
file-shrunk-ext = Only .png, .jpg and .jpeg names can be put as shrunk (shrunk=true)
file-shrunk-content-type = The Content-Type of a shrunk file (shrunk=true) is image/webp
file-shrunk-content = The content of a shrunk file (shrunk=true) is not in WebP format
file-original-without-shrunk = Give originalSize, originalSha256 and originalType only with shrunk=true
files-n-needs-key-name = When giving n, also give key and name

## Reply state and review marks (src/marks.rs)

reply-state = state must be waiting or answered
reply-on = on must be one of ceo, pm, review, tpm (ceo and pm are the same)
reply-not-waiting = That page is not waiting for a reply from the party named in on (nothing was changed)
review-verdict-kind = A verdict can be written only on a page whose kind is review
review-targets = targets takes up to 100 entries, each a path of a page stored here (/<project>/<key>/<kind>-<n>.html) or an https URL (up to 2048 characters)
review-targets-full = Adding these would put more than 100 targets on one page (nothing was changed)

## Page tokens (src/token.rs). One message per search, because word order differs between languages

token-broken = Cannot read nextToken (pass the nextToken from the previous answer unchanged)
token-other-pages = Cannot read nextToken (it is not a nextToken of the page search)
token-other-files = Cannot read nextToken (it is not a nextToken of the file search)
token-other-sort = Pass a nextToken from an answer with the same sort

## The binary (src/main.rs). There is no request, so it follows the environment (LC_ALL, then LC_MESSAGES, then LANG)

usage = Usage: artifact-shelf-server (/artifact-shelf-server inside the image; starts from environment variables such as ARTIFACT_SHELF_DB and ARTIFACT_SHELF_LISTEN; takes no arguments to serve), artifact-shelf-server unshrink <backup from before shrinking> (writes the shrunk images in the DB at ARTIFACT_SHELF_DB back to their contents in the backup)
