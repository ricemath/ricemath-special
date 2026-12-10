#!/usr/bin/env bash
# One-time edit of the Go module path, fixture paths and repository-file helpers.
set -eu
cd "$(dirname "$0")/../go"
OLD=github.com/ricemath/ricemath-special-rust/go
grep -rl "$OLD" . ../docs/go.md ../README.md | xargs sed -i "s#$OLD#ricemath.com/special#g"
sed -i 's#^module .*#module ricemath.com/special#' go.mod
sed -i '1s#.*#//go:build cgo \&\& ricemath_capi#' cgo/specialcgo.go cgo/specialcgo_test.go
mkdir -p testdata/fixtures
cp ../tests/fixtures/MANIFEST ../tests/fixtures/values.tsv ../tests/fixtures/values_f32.tsv testdata/fixtures/
sed -i 's#"\.\./\.\./tests/fixtures/"#"../testdata/fixtures/"#' cgo/specialcgo_test.go
sed -i 's#"\.\./tests/fixtures/"#"testdata/fixtures/"#' replay_test.go special_test.go
sed -i 's#fixture.Read("\.\./tests/data/" + file)#repoTable(t, "tests/data/"+file)#' gamma_ratio_test.go incomplete_gamma_test.go polygamma_test.go
sed -i 's#file := "\.\./tests/data/" + name#file := "tests/data/" + name#; s#fixture.Read(file)#repoTable(t, file)#' erfcx_test.go
sed -i 's#os.DirFS("\.\./tests/data")#repoDir(t, "tests/data")#' incomplete_beta_test.go
sed -i 's#os.DirFS("\.\./src")#repoDir(t, "src")#' polygamma_test.go
sed -i 's#data, err := os.ReadFile("\.\./docs/go.md")#data, err := repoFile(t, "docs/go.md"), error(nil)#' docs_test.go
sed -i 's#data, err := os.ReadFile("\.\./Cargo.toml")#data, err := repoFile(t, "Cargo.toml"), error(nil)#' special_test.go
