# Text the CLI (pagetray) prints (English). Japanese lives in ../ja/main.ftl (same keys and the same variable names; a test checks both).
# One message per line (key = text). Wording follows the server's locales/en/main.ftl and the glossary of the docs (docs/po/en.po).
# Two big parts: the help text (the first three sections; the code builds those keys from the command tree, src/help.rs) and
# the output text (the last section; the code names those keys literally, src/i18n.rs text and text_with).

## Help: command descriptions (help-<command path>) and argument descriptions (help-<command path>-<argument id>).
## The top command is help-pagetray, and its arguments (available on every command) are help-<argument id>. `_` in an argument id becomes `-`.

help-pagetray = Work with the page store (pagetray)
help-url = URL of the page store
help-lang = Language (when omitted, decided from the environment variables PAGETRAY_LANG, LC_ALL, LC_MESSAGES, LANG; English if none is set)

help-status = Check that the page store is alive and show the server version
help-status-json = Print as JSON

help-page = Find, read, put, and delete pages

help-page-list = Find pages with filters (newest first)
help-page-list-project = Project name (`.` builds it from the path of the current folder). Any project when omitted
help-page-list-key = Issue Key
help-page-list-kind = Kind (brief, plan, result, and so on)
help-page-list-role = Role of the actor that put it
help-page-list-workspace = Workspace of the actor that put it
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

help-page-put = Put a page (the page store decides the number; putting again gives the next number)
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
help-file-list-role = Role of the actor that put it
help-file-list-workspace = Workspace of the actor that put it
help-file-list-q = Search the text of names (`<stem>.<ext>`)
help-file-list-oldest = Print oldest first
help-file-list-limit = How many to print (1-1000). If there are more, the next token is printed to stderr
help-file-list-next-token = Continue the previous answer (pass the next token printed before as is; same filters and order only)
help-file-list-json = Print as JSON. Naming fields like `name,url` prints only those fields

help-file-view = Print the content of a file (images and PDFs are not printed to a terminal; use -o or a pipe)
help-file-view-file = File URL, or `<project>/<key>/files/<stem>-<number>.<ext>`
help-file-view-output = Write the content to a file

help-file-put = Put a file (the page store decides the number; putting again under the same name gives the next number)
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
help-backup-output = File to write the copy to (it contains the bodies of all pages put; do not keep it in a repo or in CI)

help-api = Call the page store API directly (also reaches operations that have no command yet)
help-api-path = Path inside the page store (such as `/api/pages`)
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

## Output text (messages printed to stdout and stderr). None yet (still Japanese in the code; the next stage of AI-48 moves them here).
