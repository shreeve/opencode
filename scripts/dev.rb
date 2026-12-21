# Shared entry point for /sync, /restart, and /update. Run with macOS system Ruby.
require "fileutils"
require "json"
require "open3"
require "tmpdir"
require "yaml"

ROOT = File.join(Dir.home, "Data/Code/opencode")
REPO = File.join(ROOT, "upstream")
LOCAL = File.join(ROOT, "local")
STATE = File.join(ROOT, ".integration")
MANIFEST = File.join(ROOT, "integration.yaml")
DESKTOP = File.join(__dir__, "desktop.sh")
TARGET = File.join(LOCAL, "packages/desktop/target/dev-fast/opencode-desktop")
ENV["PATH"] = "#{Dir.home}/.local/bin:/opt/homebrew/bin:/usr/local/bin:#{ENV['PATH']}"
ENV["GIT_TERMINAL_PROMPT"] = "0"
$stdout.sync = true

def git(dir, *args)
  out, err, status = Open3.capture3("git", "-C", dir, *args)
  abort "#{File.basename(dir)}: git #{args.first} failed\n#{err}#{out}" unless status.success?
  out.strip
end

def commit(ref)
  out, _, status = Open3.capture3("git", "-C", REPO, "rev-parse", "--verify", "--end-of-options", "#{ref}^{commit}")
  abort "Cannot resolve #{ref} to a commit." unless status.success?
  out.strip
end

def clean(dir, branch)
  abort "#{dir}: expected branch #{branch}" unless git(dir, "branch", "--show-current") == branch
  status = git(dir, "status", "--porcelain", "--untracked-files=normal")
  abort "#{branch} has uncommitted changes. Commit or set them aside before syncing:\n#{status.lines.first(12).join}" unless status.empty?
  meta = git_dir(dir)
  %w[MERGE_HEAD CHERRY_PICK_HEAD REVERT_HEAD rebase-merge rebase-apply sequencer].each do |path|
    abort "#{branch}: unfinished Git operation (#{path})" if File.exist?(File.join(meta, path))
  end
end

def git_dir(dir)
  git(dir, "rev-parse", "--absolute-git-dir")
end

def inputs(names)
  clean(LOCAL, "local")
  trees = git(REPO, "worktree", "list", "--porcelain", "-z").split("\0\0")
  names.to_h do |name|
    ref = "refs/heads/#{name}"
    tree = trees.find { |entry| entry.split("\0").include?("branch #{ref}") }
    clean(tree.split("\0").first.delete_prefix("worktree "), name) if tree
    [name, commit(ref)]
  end
end

def fetch(base)
  refs = %w[dev production].map { |name| "refs/heads/#{name}:refs/remotes/upstream/#{name}" }
  case base
  when "upstream/dev", "upstream/production"
    ref = "refs/remotes/#{base}"
  when /\A[0-9a-fA-F]{7,40}\z/
    ref = base
    refs << base if base.length == 40 && !system("git", "-C", REPO, "cat-file", "-e", "#{base}^{commit}", err: File::NULL)
  else
    ref = "refs/tags/#{base.delete_prefix('refs/tags/')}"
    git(REPO, "check-ref-format", ref)
    refs << "#{ref}:#{ref}"
  end
  puts "Fetching #{base} from upstream…"
  git(REPO, "fetch", "--no-tags", "--atomic", "upstream", *refs)
  commit(ref)
end

def combine(dir, base, tips)
  dev = commit("refs/remotes/upstream/dev")
  included = []
  tips.each do |name, tip|
    # An empty worktree tracking dev must never advance a pinned release.
    fork = git(REPO, "merge-base", dev, tip)
    next if fork == tip || git(dir, "merge-base", "HEAD", tip) == tip
    abort "#{name} requires upstream changes outside the pinned base" unless git(REPO, "merge-base", base, fork) == fork
    puts "Merging #{name} (#{tip[0, 10]})"
    git(dir, "-c", "rerere.enabled=false", "merge", "--no-edit", "--no-gpg-sign", "--ff",
        "--no-autostash", "-m", "chore(desktop): integrate #{name} into Dev", tip)
    included << name
  end
  included
end

def desktop(dir, *args)
  ok = system("/bin/bash", DESKTOP, *args, chdir: File.join(dir, "packages/desktop"))
  abort "Desktop #{args.first} failed." unless ok
end

def verify(dir, tmp, record)
  puts "Building #{record.fetch('head')[0, 10]} and rendering a fixture…"
  desktop(dir, "build", JSON.generate(record))
  snap = File.join(tmp, "preview.png")
  home = File.join(tmp, "home")
  Dir.mkdir(home)
  ok = system("ripsaw", "run", "-l", "opencode:preview", "-t", "1m", "--",
              "/usr/bin/env", "HOME=#{home}", TARGET, "--fixture", "apps/desktop/assets/fixture.json",
              "--scene", "new-navigation-busy", "--size", "1010x640", "--scale", "1",
              "--snap", snap, chdir: File.join(dir, "packages/desktop"))
  abort "Desktop preview failed; local was left in place." unless ok && File.size?(snap)
  abort "Candidate changed while building" unless git(dir, "status", "--porcelain").empty? && git(dir, "rev-parse", "HEAD") == record["head"]
end

def sync
  raw = File.read(MANIFEST)
  config = YAML.safe_load(raw)
  abort "Expected base and branches in integration.yaml" unless config.is_a?(Hash) && config.size == 2 && config.key?("base") && config.key?("branches")
  names = config["branches"]
  pin = config["base"]
  abort "Invalid base" unless pin.is_a?(String) && !pin.empty?
  abort "Expected a list of distinct contribution branches" unless names.is_a?(Array) && names.uniq == names
  names.each do |name|
    abort "Invalid contribution: #{name.inspect}" unless name.is_a?(String) && !%w[local dev].include?(name)
    git(REPO, "check-ref-format", "refs/heads/#{name}")
  end
  old = commit("refs/heads/local")
  tips = inputs(names)
  base = fetch(pin)
  puts "Base: #{pin} #{base[0, 10]}"
  record = { "base" => base, "tips" => tips }
  previous = File.join(STATE, "#{old}.json")
  saved = JSON.parse(File.read(previous)) if File.file?(previous)
  unless saved && saved["head"] == old
    unique = git(LOCAL, "rev-list", "--first-parent", "--no-merges", "--max-count=1", old,
                 "--not", "--exclude=local", "--branches", "--remotes=upstream", base)
    abort "Commit #{unique} is unique to local. Save it on a contribution branch before syncing." unless unique.empty?
  end
  reuse = saved && saved["base"] == base && saved["tips"].to_a == tips.to_a

  Dir.mktmpdir("opencode-sync-") do |tmp|
    dir = File.join(tmp, "candidate")
    git(REPO, "worktree", "add", "--quiet", "--detach", dir, reuse ? old : base)
    begin
      record["branches"] = reuse ? saved.fetch("branches") : combine(dir, base, tips)
      record["head"] = git(dir, "rev-parse", "HEAD")
      puts "Contributions: #{record['branches'].empty? ? 'base only' : record['branches'].join(', ')}"
      verify(dir, tmp, record)
    ensure
      # Only the disposable detached checkout can contain an unfinished merge.
      git(REPO, "worktree", "remove", "--force", dir)
    end
  end

  abort "Manifest or branches changed during sync" unless File.read(MANIFEST) == raw && inputs(names) == tips && commit("refs/heads/local") == old
  head = record.fetch("head")
  pending = File.join(STATE, "pending.json")
  File.write(pending, JSON.pretty_generate(record) + "\n")
  File.rename(pending, File.join(STATE, "#{head}.json"))
  if head != old
    backup = "refs/opencode/backups/#{old}"
    git(REPO, "update-ref", backup, old)
    puts "Previous local: #{backup}"
    git(LOCAL, "reset", "--keep", head)
  end
  puts "Verified local: #{old[0, 10]} -> #{head[0, 10]}"
  head
end

def run(mode)
  abort "Expected local/ on branch local" unless git(LOCAL, "branch", "--show-current") == "local"
  abort "Checkouts must share the workspace repository" unless git(LOCAL, "rev-parse", "--path-format=absolute", "--git-common-dir") == git_dir(REPO)
  if mode == "restart"
    head = commit("refs/heads/local")
    path = File.join(STATE, "#{head}.json")
    desktop(LOCAL, "build", File.file?(path) ? File.read(path) : "")
  else
    head = sync
    return if mode == "sync"
    clean(LOCAL, "local")
  end
  abort "local changed before installation" unless git(LOCAL, "rev-parse", "HEAD") == head
  desktop(LOCAL, "install")
end

if $PROGRAM_NAME == __FILE__
  begin
    mode = ARGV.first
    abort "Usage: dev.rb sync|update|restart" unless %w[sync update restart].include?(mode)
    abort "OpenCode workspace not found" unless File.directory?(REPO) && File.directory?(LOCAL)
    FileUtils.mkdir_p(STATE)
    File.open(File.join(STATE, "lock"), "w") do |lock|
      abort "Another Dev command is running." unless lock.flock(File::LOCK_EX | File::LOCK_NB)
      run(mode)
    end
  rescue Psych::Exception, JSON::ParserError, SystemCallError => e
    abort e.message
  end
end
