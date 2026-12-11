package special

import (
	"bytes"
	"os"
	"testing"
)

var licenseNames = []string{"LICENSE-MIT", "LICENSE-APACHE", "NOTICE"}

// TestLicenceFilesPresent checks that the module folder holds each licence file and that it is not empty.
func TestLicenceFilesPresent(t *testing.T) {
	for _, name := range licenseNames {
		data, err := os.ReadFile(name) //nolint:gosec // Names come only from the fixed list above.
		if err != nil {
			t.Errorf("%s: %v", name, err)
			continue
		}
		if len(data) == 0 {
			t.Errorf("%s: the file is empty", name)
		}
	}
}

// TestLicenceFilesMatchRoot checks that each copy equals the file at the repository root.
func TestLicenceFilesMatchRoot(t *testing.T) {
	for _, name := range licenseNames {
		root := repoFile(t, name)
		copyData, err := os.ReadFile(name) //nolint:gosec // Names come only from the fixed list above.
		if err != nil {
			t.Errorf("%s: %v", name, err)
			continue
		}
		if !bytes.Equal(root, copyData) {
			t.Errorf("%s: the copy in go/ differs from the root file", name)
		}
	}
}
