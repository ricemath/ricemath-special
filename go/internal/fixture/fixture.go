// Package fixture reads the shared, tab-separated oracle tables.
package fixture

import (
	"bufio"
	"errors"
	"fmt"
	"io"
	"os"
	"strconv"
	"strings"
)

// Table preserves the column names and raw fields of an oracle table.
type Table struct {
	Columns []string
	Rows    [][]string
}

// Read skips comment lines and rejects rows with a different field count.
func Read(path string) (*Table, error) {
	f, err := os.Open(path) //nolint:gosec // Callers choose local fixture files; arbitrary paths are intentional.
	if err != nil {
		return nil, fmt.Errorf("open fixture: %w", err)
	}
	table, err := parse(f)
	if closeErr := f.Close(); closeErr != nil && err == nil {
		return nil, fmt.Errorf("close fixture: %w", closeErr)
	}
	return table, err
}

// Parse a fixture stream: skip comment lines and reject rows with a different field count.
func parse(r io.Reader) (*Table, error) {
	table := &Table{}
	scanner := bufio.NewScanner(r)
	for line := 1; scanner.Scan(); line++ {
		if strings.HasPrefix(scanner.Text(), "#") {
			continue
		}
		fields := strings.Split(scanner.Text(), "\t")
		switch {
		case table.Columns == nil:
			table.Columns = fields
		case len(fields) != len(table.Columns):
			return nil, fmt.Errorf("fixture line %d: got %d fields, want %d", line, len(fields), len(table.Columns))
		default:
			table.Rows = append(table.Rows, fields)
		}
	}
	if err := scanner.Err(); err != nil {
		return nil, fmt.Errorf("read fixture: %w", err)
	}
	if table.Columns == nil {
		return nil, errors.New("fixture has no header")
	}
	return table, nil
}

// Col returns the index of name, or -1 if absent.
func (t *Table) Col(name string) int {
	for i, column := range t.Columns {
		if column == name {
			return i
		}
	}
	return -1
}

// Float parses a number, including nan and signed inf; '-' is absent.
func Float(field string) (v float64, ok bool, err error) {
	if field == "-" {
		return 0, false, nil
	}
	v, err = strconv.ParseFloat(field, 64)
	return v, err == nil, err
}

// Floats parses a separated list; '-' denotes no values.
func Floats(field, sep string) ([]float64, error) {
	if field == "-" {
		return nil, nil
	}
	parts := strings.Split(field, sep)
	values := make([]float64, len(parts))
	for i, part := range parts {
		v, ok, err := Float(part)
		if err != nil {
			return nil, fmt.Errorf("fixture list field %d: %w", i, err)
		}
		if !ok {
			return nil, fmt.Errorf("fixture list field %d is absent", i)
		}
		values[i] = v
	}
	return values, nil
}
