## How a file changed, in words: a tooltip in Rivet Edit's Git panel and file tree.

change-unchanged = Unchanged
change-modified = Modified
change-type-changed = Type changed
change-added = Added
change-deleted = Deleted
change-renamed = Renamed
change-copied = Copied
change-untracked = New, not tracked yet
change-conflicted = Conflict

## The branch's name where there's no branch to name.

# $commit is the commit's short id, as in "1a2b3c4d (detached)".
branch-detached = { $commit } (detached)
branch-no-commits = No commits

## What went wrong running git. Git's own complaints are shown as git writes them.

git-missing = Git isn't installed
# $error is the system's reason, in its own words.
git-run-failed = Couldn't run git: { $error }
git-init-lost = Git made the repository but can't find it
git-delete-failed = Couldn't delete { $path }: { $error }
git-stdin-failed = Couldn't hand the text to git: { $error }
git-no-message = Write a message for the commit first
git-no-branch = Not on a branch
git-no-remote = There's no remote to push to
