package special_test

// must1 returns v and panics when err is set; example code uses it where a call must succeed.
func must1[V any](v V, err error) V {
	if err != nil {
		panic(err)
	}
	return v
}
