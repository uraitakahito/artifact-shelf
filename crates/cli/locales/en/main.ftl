# Text the CLI (artifact-shelf) prints (English). Japanese lives in ../ja/main.ftl (same keys and the same variable names; a test checks both).
# One message per line (key = text). Wording follows the server's locales/en/main.ftl and the glossary of the docs (docs/po/en.po).
# Two big parts: the help text (the first three sections; the code builds those keys from the command tree, src/help.rs) and
# the output text (the last section; the code names those keys literally, src/i18n.rs text and text_with).

## Help: command descriptions (help-<command path>) and argument descriptions (help-<command path>-<argument id>).
## The top command is help-artifact-shelf, and its arguments (available on every command) are help-<argument id>. `_` in an argument id becomes `-`.

help-artifact-shelf = Work with the store of pages and files (artifact-shelf)
help-url = URL of the store
help-lang = Language (when omitted, decided from the environment variables ARTIFACT_SHELF_LANG, LC_ALL, LC_MESSAGES, LANG; English if none is set)

help-status = Check that the store is alive and show the server version
help-status-json = Print as JSON

help-page = Find, read, put, and delete pages

help-page-list = Find pages with filters (newest first)
help-page-list-project = Project name (`.` builds it from the path of the current folder). Any project when omitted
help-page-list-key = Issue Key
help-page-list-kind = Kind (brief, plan, result, and so on)
help-page-list-role = Role of the member that put it
help-page-list-workspace = Workspace of the member that put it
help-page-list-q = Search the text of titles and bodies
help-page-list-reply = Filter by reply state (waiting: awaiting reply only; answered: answered only)
help-page-list-on = The waiting party when filtering with --reply (default: pm)
help-page-list-verdict = Filter by review verdict
help-page-list-oldest = Print oldest first
help-page-list-limit = How many to print (1-1000). If there are more, the next token is printed to stderr
help-page-list-next-token = Continue the previous answer (pass the next token printed before as is; same filters and order only)
help-page-list-json = Print as JSON. Naming fields like `key,url` prints only those fields

help-page-view = Print the body of a page
help-page-view-page = Page URL, or `<project>/<key>/<kind>-<number>`
help-page-view-web = Open it in the browser instead of printing the body
help-page-view-output = Write the body to a file

help-page-put = Put a page (the store decides the number; putting again gives the next number)
help-page-put-file = HTML file to put (`-` is stdin)
help-page-put-project = Project name (`.` builds it from the path of the current folder)
help-page-put-key = Issue Key
help-page-put-kind = Kind (brief, plan, result, and so on; starts with a lowercase letter; lowercase letters, digits, and -; up to 32 characters)
help-page-put-role = Role of the person putting it
help-page-put-workspace = Workspace of the person putting it
help-page-put-json = Print the record of the page as JSON (default: only the URL)

help-page-delete = Delete pages (cannot be undone). Lists what would be deleted first, and deletes only with --yes
help-page-delete-pages = URL of a page to delete, or `<project>/<key>/<kind>-<number>` (for a name starting with `-`, use the URL or write it after `--`)
help-page-delete-project = Delete the pages of this project (all pages of the project without --key). Not read from the environment variable
help-page-delete-key = Only the pages of this Key
help-page-delete-kind = Only the pages of this kind
help-page-delete-yes = Really delete, instead of only showing the list

help-page-reply = Set the reply state of a page (awaiting reply or answered)
help-page-reply-page = Page URL, or `<project>/<key>/<kind>-<number>`
help-page-reply-waiting = Mark as awaiting reply
help-page-reply-answered = Mark as answered
help-page-reply-on = The waiting party (default: pm). When marking as answered, only a page waiting on this party changes
help-page-reply-json = Print the record of the page as JSON (default: one line with the state and the URL)

help-page-watch = Print one line each time a page is put (keeps waiting until stopped)
help-page-watch-json = Print each one as a single line of JSON

help-file = Find, read, put, and delete files (images, PDFs, text files)

help-file-list = Find files with filters (newest first)
help-file-list-project = Project name (`.` builds it from the path of the current folder). Any project when omitted
help-file-list-key = Issue Key
help-file-list-role = Role of the member that put it
help-file-list-workspace = Workspace of the member that put it
help-file-list-q = Search the text of names (`<stem>.<ext>`)
help-file-list-oldest = Print oldest first
help-file-list-limit = How many to print (1-1000). If there are more, the next token is printed to stderr
help-file-list-next-token = Continue the previous answer (pass the next token printed before as is; same filters and order only)
help-file-list-json = Print as JSON. Naming fields like `name,url` prints only those fields

help-file-view = Print the content of a file (images and PDFs are not printed to a terminal; use -o or a pipe)
help-file-view-file = File URL, or `<project>/<key>/files/<stem>-<number>.<ext>`
help-file-view-output = Write the content to a file

help-file-put = Put a file (the store decides the number; putting again under the same name gives the next number)
help-file-put-file = File to put
help-file-put-project = Project name (`.` builds it from the path of the current folder)
help-file-put-key = Issue Key
help-file-put-name = Name to put it under (`<stem>.<ext>`). Built from the file's name when omitted
help-file-put-role = Role of the person putting it
help-file-put-workspace = Workspace of the person putting it
help-file-put-reviewed = I opened the content and checked that no secrets or personal information show in it (required for images and PDFs)
help-file-put-allow-secret = Put a text file even if it contains something shaped like a secret
help-file-put-json = Print the record of the file as JSON (default: the URL and the reference to use from pages)

help-file-delete = Delete files (cannot be undone). Lists what would be deleted first, and deletes only with --yes
help-file-delete-files = URL of a file to delete, or `<project>/<key>/files/<stem>-<number>.<ext>` (for a name starting with `-`, use the URL or write it after `--`)
help-file-delete-project = Delete the files of this project (all files of the project without --key). Not read from the environment variable
help-file-delete-key = Only the files of this Key
help-file-delete-name = Only the files with this name (`<stem>.<ext>`; every number)
help-file-delete-yes = Really delete, instead of only showing the list

help-backup = Take a copy of the DB (a single SQLite file)
help-backup-output = File to write the copy to (it contains the bodies of all pages and the contents of all files put; do not keep it in a repo or in CI)

help-api = Call the store API directly (also reaches operations that have no command yet)
help-api-path = Path inside the store (such as `/api/pages`)
help-api-method = HTTP method (default: GET; POST when --input is given)
help-api-fields = Query parameter (`NAME=VALUE`; may be repeated)
help-api-input = File to send as the request body (`-` is stdin)
help-api-content-type = Type of the body (text/html to put a page; the file's type to put a file)

help-completion = Print a shell completion script
help-completion-shell = Shell name

## Help: value names of arguments (value-<argument id>). Only arguments that have this key get their value name replaced (others keep the name written in the code).

value-project = NAME
value-name = NAME
value-role = ROLE
value-kind = KIND
value-q = TEXT
value-reply = STATE
value-on = PARTY
value-verdict = VERDICT
value-limit = N
value-next-token = TOKEN
value-json = FIELDS
value-fields = NAME=VALUE

## Help: descriptions of the values to choose from (choice-<value type>-<value>). Shown under "Possible values:" in --help and in zsh and fish completion.

choice-reply-waiting = Awaiting reply (asked for, not answered yet)
choice-reply-answered = Answered
choice-party-pm = Product Manager (the same as omitting it)
choice-party-review = The review seat (a review brief)
choice-party-tpm = The TPM (a review escalated without a verdict)
choice-verdict-approve = Looks good
choice-verdict-concerns = Has concerns
choice-verdict-reject = Must be fixed
choice-verdict-not-assessed = Could not be assessed

## Output text (messages printed to stdout and stderr; out-<what the message says>). The code names these keys literally (src/i18n.rs text and text_with).
## The code adds the leading "artifact-shelf: " and the newline at the end of a line. Output that spans lines is split into one key per line.
## A message is not reused by filling in the name of a thing or its counter (word order differs by language, so pages and files have their own messages).
## Counts are written so that they read the same for one and for many ("Pages to delete (1; …)").

# Asking the page store (src/client.rs). In out-refused, what is the message that says what was attempted (the …-refused keys), and message is the reason the page store gives.
out-url-not-http = The page store URL must start with http:// (only a page store on this Mac is supported): { $url }
out-refused = { $what } ({ $status } { $kind }): { $message }
out-no-answer-in-time = No answer within 10 seconds
out-request-unbuildable = Cannot build the request: { $error }
out-request-unbuildable-uri = Cannot build the request ({ $uri }): { $error }
out-not-api-shape = The answer from the page store ({ $url }) does not match the API (wrong page store URL?): { $error }
out-down = The page store ({ $url }) does not respond: { $why }
out-content-type-not-header = Cannot make a header from the type of the body (--content-type) ({ $value }): { $error }
out-answer-unreadable-in-time = Cannot read the answer from the page store: not finished within 10 seconds
out-answer-unreadable = Cannot read the answer from the page store: { $error }
out-answer-stalled = Nothing arrived from the page store for { $seconds } seconds (it stopped midway)
out-answer-cut = The answer from the page store was cut off midway: { $error }
out-unknown-operation = The page store ({ $url }) does not know an operation that this CLI (artifact-shelf { $version }) calls (the page store is an older version). Upgrade the page store so that the versions match

# Every command (src/main.rs, src/output.rs)
out-cannot-start = Cannot start: { $error }
out-cannot-write-output = Cannot write the output: { $error }
out-stdin-unreadable = Cannot read stdin: { $error }
out-file-unreadable = Cannot read the file ({ $file }): { $error }
out-cannot-write-file = Cannot write to the file ({ $file }): { $error }
out-no-delete = ARTIFACT_SHELF_NO_DELETE is set, so this command does not delete (nothing has been deleted)
out-browser-failed = { $program } could not open it ({ $status }): { $url }
out-browser-unrunnable = Cannot run { $program } ({ $error }). URL: { $url }
out-json-unknown-field = No such field for --json: { $field } (available: { $fields })
out-project-here-unknown = Cannot determine the current folder: { $error }
out-project-name = A project name is letters, digits, and . _ - up to 255 characters: { $name }

# status
out-status-refused = The page store did not answer that it is alive
out-status-store = Page store: { $url } ({ $state })
out-status-alive = alive
out-status-server-version = Server version: { $version }
out-status-cli-version = artifact-shelf version: { $version }

# backup
out-backup-refused = The page store did not return a copy of the DB
out-backup-cannot-write = Cannot write the copy ({ $file }): { $error }
out-backup-not-sqlite = Not a SQLite file
out-backup-stopped = Stopped by a signal ({ $signal }). The partly written copy was deleted ({ $file })
out-backup-done = Copied: { $file } ({ $size } bytes)
out-signal-unavailable = Cannot listen for the stop signals: { $error }

# api
out-api-path = The path must start with / (such as /api/pages): { $path }
out-api-field = Write --field as NAME=VALUE: { $field }
out-api-refused = The page store returned { $status } { $kind }: { $method } { $path }

# Both page and file (listing, the check before deleting, the separator when listing values)
out-list-refused = The page store did not return the list
out-more = There are more (for the next batch, run the same command with --next-token { $token })
out-delete-confirm-hint = To delete, add --yes to the same command
out-list-separator = {", "}

# page
out-page-list-empty = No matching pages
out-page-name-usage = Write a page URL or <project>/<key>/<kind>-<number>: { $page }
out-page-reply-refused = Cannot set the reply state: { $url }
out-page-view-refused = Cannot read the page: { $url }
out-page-put-refused = The page store did not accept the page
out-page-delete-usage = Write the URL of a page to delete, or --project <NAME> [--key <KEY> [--kind <KIND>]]
out-page-delete-none = No pages to delete in the page store
out-page-delete-confirm = Pages to delete ({ $n }; cannot be undone; nothing deleted yet):
out-page-delete-done = Deleted pages ({ $n }):
out-page-delete-refused = The page store did not delete them
out-page-watch-refused = The page store did not stream new pages

# file
out-file-list-empty = No matching files
out-file-name-usage = Write a file URL or <project>/<key>/files/<stem>-<number>.<ext>: { $file }
out-file-view-binary = The content of images and PDFs is not printed to a terminal. Write it to a file with -o <file>, or use a pipe
out-file-view-refused = Cannot read the file: { $url }
out-file-put-name = --name is <stem>.<ext>. The stem is lowercase letters, digits, and - _ up to 64 characters (starting with a lowercase letter or a digit): { $name }
out-file-put-no-extension = The file's name has no extension. Give it a name with --name <stem>.<ext>: { $file }
out-file-put-type = .{ $ext } cannot be put (accepted: { $types })
out-file-put-empty = The file is empty: { $file }
out-file-put-too-large = The file is too large ({ $size } bytes; up to { $mib } MiB each): { $file }
out-file-put-mismatch = The content does not look like a .{ $ext } file: { $file }
out-file-put-exif = Note: this JPEG has EXIF, which may include where it was taken (location information). To remove it, strip it with exiftool -all= or the like before putting: { $file }
out-file-put-secret = Something shaped like a secret (token, key) is in the file (lines: { $lines }), so it is not put (nothing was sent). Remove it and put again. To put it on purpose, add --allow-secret: { $file }
out-file-put-secret-allowed = Note: something shaped like a secret (token, key) is in the file (lines: { $lines }), but --allow-secret is given, so it is put: { $file }
out-file-put-unreviewed = A person must look at images and PDFs before they are put (nothing was sent). Open the file (with the Read tool if you are an agent), check that no tokens, keys, personal information, other people's screens, or paths of this Mac (such as the name of the home folder) show in it, and run again with --reviewed: { $file }
out-file-put-refused = The page store did not accept the file
out-file-delete-usage = Write the URL of a file to delete, or --project <NAME> [--key <KEY> [--name <stem>.<ext>]]
out-file-delete-name = --name is <stem>.<ext>: { $name }
out-file-delete-none = No files to delete in the page store
out-file-delete-confirm = Files to delete ({ $n }; cannot be undone; nothing deleted yet):
out-file-delete-done = Deleted files ({ $n }):
out-file-delete-refused = The page store did not delete them
