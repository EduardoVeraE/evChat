# Build an unsigned, local MSI with the same WiX toolchain as the base project.
binary, package, version, arch = ARGV
unless binary && File.file?(binary) && package && !File.exist?(package) &&
       version&.match?(/\A\d+\.\d+\.\d+\z/) && %w[x64 arm64].include?(arch)
  abort "usage: build-evchat-msi.rb BINARY NEW-MSI VERSION x64|arm64"
end

repo = File.expand_path("../..", __dir__)
product = File.readlines(File.join(repo, "product.env"), chomp: true)
  .filter_map { |line| line.match(/\A(EVCHAT_[A-Z_]+)='([^']+)'\z/)&.captures }.to_h
success = system(
  "wix", "build", File.join(__dir__, "evchat.wxs"),
  "-arch", arch, "-ext", "WixToolset.Util.wixext",
  "-d", "Version=#{version}", "-d", "Repo=#{repo}",
  "-d", "Binary=#{File.expand_path(binary)}",
  "-d", "ProductName=#{product.fetch("EVCHAT_NAME")}",
  "-d", "Slug=#{product.fetch("EVCHAT_SLUG")}",
  "-d", "AppId=#{product.fetch("EVCHAT_APP_ID")}",
  "-d", "Repository=#{product.fetch("EVCHAT_REPOSITORY")}",
  "-pdbtype", "none", "-o", package
)
abort "WiX 5 and its Util extension are required; see packaging/README.md" if success.nil?
abort "MSI build failed (#{$?})" unless success
