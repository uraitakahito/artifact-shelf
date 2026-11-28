# Text the CLI (pagetray) prints (English). Japanese lives in ../ja/main.ftl (same keys and the same variable names; a test checks both).
# One message per line (key = text). Wording follows the server's locales/en/main.ftl and the glossary of the docs (docs/po/en.po).
# Two big parts: the help text (the first three sections; the code builds those keys from the command tree, src/help.rs) and
# the output text (the last section; the code names those keys literally, src/i18n.rs text and text_with).
