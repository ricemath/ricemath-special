# Install

## Requirements

- Go 1.24 or later (the `go` line of [go.mod](go.mod)).
- No C compiler.

## Install

```sh
go get ricemath.com/special@latest
```

To fix a version, use `go get ricemath.com/special@v0.1.1`.

Import the package:

```go
import "ricemath.com/special"
```

## Check

```go
package main

import (
	"fmt"

	"ricemath.com/special"
)

func main() {
	v, _ := special.Erf(0.5)
	fmt.Println(v)
}
```

## GOPROXY=direct

With `GOPROXY=direct`, use Go 1.25 or later. The ricemath.com go-import page names the `go/` folder of the repository, and Go reads it from version 1.25.

## Offline builds

Run `go mod vendor`. Then build with `go build -mod=vendor`.

## Work from a clone

```sh
git clone https://github.com/ricemath/ricemath-special
cd ricemath-special/go
go test ./...
```

The tests that need the repository run only in a clone.

## For maintainers

The folder `cgo` holds a package that calls the Rust C library. It builds only with the tag `ricemath_capi`. See [CONTRIBUTING.md](CONTRIBUTING.md).
