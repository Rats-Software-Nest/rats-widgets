from os import environ

project = "rats-widgets"
language = "pt_BR"
release = environ.get("RATS_WIDGETS_DOC_VERSION", "desenvolvimento")
extensions = ["myst_parser"]
exclude_patterns = ["_build"]
html_theme = "alabaster"
html_static_path = ["_static"]
html_css_files = ["rats.css"]
templates_path = ["_templates"]
