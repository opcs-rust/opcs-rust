# Publishing the website.
#
# opcs-rust.github.io/ is a git subtree. `git subtree split` replays that
# directory's history as a standalone commit whose root is the site itself;
# pushing it to the pages repo fires that repo's deploy workflow.
#
# Requires a `pages` remote pointing at the pages repo, e.g.
#   git remote add pages git@github.com:opcs-rust/opcs-rust.github.io.git

PAGES_REMOTE := pages
PAGES_PREFIX := opcs-rust.github.io

.PHONY: publish github-pages

publish:
	@git diff --quiet --ignore-submodules HEAD -- $(PAGES_PREFIX) \
		|| { echo "error: uncommitted changes in $(PAGES_PREFIX); commit them first"; exit 1; }
	git fetch $(PAGES_REMOTE)
	git push $(PAGES_REMOTE) \
		"$$(git subtree split -q --prefix=$(PAGES_PREFIX))":refs/heads/main \
		--force-with-lease

# Plain `git subtree push`: refuses non-fast-forwards. Prefer `publish`.
github-pages:
	bin/make-github-pages
