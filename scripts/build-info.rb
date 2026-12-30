# Run from the desktop Cargo workspace. Only the build reads the local Git database.
require "json"
require "yaml"

def git(*args)
  output = IO.popen(["git", *args], &:read)
  abort "Cannot read build information: git #{args.first} failed" unless $?.success?
  output.strip
end

root = git("rev-parse", "--show-toplevel")
head = git("rev-parse", "HEAD")
dev = git("rev-parse", "upstream/dev")
if !ARGV.first.to_s.empty?
  record = JSON.parse(ARGV.first)
  abort "Build checkout differs from the verified integration" unless record.fetch("head") == head
  base = record.fetch("base")
  branches = record.fetch("branches")
else
  # Manually integrated revisions have no saved list of merged tips.
  workspace = File.expand_path("../..", git("rev-parse", "--path-format=absolute", "--git-common-dir"))
  manifest = YAML.safe_load(File.read(File.join(workspace, "integration.yaml")))
  base = git("merge-base", head, dev)
  pin = manifest.fetch("base")
  if pin != "upstream/dev" && system("git", "merge-base", "--is-ancestor", pin, head)
    base = git("rev-parse", "--verify", "#{pin}^{commit}")
  end
  branches = manifest.fetch("branches").select do |name|
    ref = "refs/heads/#{name}"
    next false unless system("git", "show-ref", "--verify", "--quiet", ref)
    shared = git("merge-base", head, ref)
    !system("git", "merge-base", "--is-ancestor", shared, base)
  end
end
ahead, behind = git("rev-list", "--count", "--left-right", "#{base}...#{dev}").split.map(&:to_i)
release = git("tag", "--list", "--sort=-version:refname", "v[0-9]*").lines.map(&:strip).find { |tag| tag.match?(/\Av\d+\.\d+\.\d+\z/) }
puts JSON.generate(
  version: JSON.parse(File.read(File.join(root, "package.json"))).fetch("version"),
  built: Time.now.strftime("%Y-%m-%d %H:%M"),
  head: head, dirty: !git("status", "--porcelain").empty?,
  base: base, commits: git("rev-list", "--count", "--no-merges", "#{base}..#{head}").to_i,
  branches: branches,
  upstream: {
    dev: dev, ahead: ahead, behind: behind,
    production: git("rev-parse", "upstream/production"), release: release
  }
)
