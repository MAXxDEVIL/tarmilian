# Maintainer: MAXxDEVIL <maxxdevil@users.noreply.github.com>
pkgname=tarmilian
pkgver=0.1.0
pkgrel=1
pkgdesc="Make Starship and Fastfetch follow your desktop palette (Omarchy, pywal, wallust, base16, KDE, GNOME)"
arch=('x86_64' 'aarch64')
url="https://github.com/MAXxDEVIL/tarmilian"
license=('MIT')
depends=()
makedepends=('cargo' 'rust')
source=("$pkgname-$pkgver.tar.gz::$url/archive/v$pkgver.tar.gz")
sha256sums=('26cee5109a228583396495131c9430c0f416f931e81b01d4b24c1ca319f34d71')

prepare() {
  cd "$pkgname-$pkgver"
  cargo fetch --locked
}

build() {
  cd "$pkgname-$pkgver"
  cargo build --release --frozen
}

check() {
  cd "$pkgname-$pkgver"
  cargo test --release --frozen
}

package() {
  cd "$pkgname-$pkgver"
  install -Dm755 "target/release/$pkgname" "$pkgdir/usr/bin/$pkgname"
  install -Dm644 LICENSE "$pkgdir/usr/share/licenses/$pkgname/LICENSE"
  install -Dm644 README.md "$pkgdir/usr/share/doc/$pkgname/README.md"
  install -Dm644 CHANGELOG.md "$pkgdir/usr/share/doc/$pkgname/CHANGELOG.md"
  install -Dm644 docs/providers.md "$pkgdir/usr/share/doc/$pkgname/providers.md"
  install -Dm644 docs/templates.md "$pkgdir/usr/share/doc/$pkgname/templates.md"
  install -Dm644 docs/integrations.md "$pkgdir/usr/share/doc/$pkgname/integrations.md"
  install -Dm644 docs/synthesis.md "$pkgdir/usr/share/doc/$pkgname/synthesis.md"
}
