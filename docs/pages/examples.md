# Worked examples

These examples use special functions to answer common questions.

## Check a high value from a gamma model

A process model has shape `a = 2` and limit `x = 3`. Both values are dimensionless. Find the upper tail probability at that limit.

```rust
use ricemath_special::{Error, gamma_q};
fn main() -> Result<(), Error> {
    let probability = gamma_q(2.0_f64, 3.0_f64)?;
    println!("upper tail = {probability}");
    Ok(())
}
```

```python
import pyrmathspecial as special

probability = special.gamma_q(2.0, 3.0)
print(f"upper tail = {probability:.17g}")
```

```text
upper tail = 0.1991482734714558
```

This is the model's chance of a value above the limit.

## Convert a normal score to a probability

A measured score is half a standard deviation above the center. The score and result are dimensionless. Find the probability between the center and that score.

```rust
use ricemath_special::{Error, erf};
fn main() -> Result<(), Error> {
    let probability = erf(0.5_f64)? / 2.0;
    println!("probability = {probability}");
    Ok(())
}
```

```python
import pyrmathspecial as special

probability = special.erf(0.5) / 2.0
print(f"probability = {probability:.17g}")
```

```text
probability = 0.26024993890652326
```

About 26 percent of values lie between the center and this score in a normal model.

## Find a beta model probability

A beta model has shapes `a = 2` and `b = 3`. Find the probability below `x = 0.4`. Shapes and limit are dimensionless.

```rust
use ricemath_special::{Error, beta_inc};
fn main() -> Result<(), Error> {
    let probability = beta_inc(2.0_f64, 3.0_f64, 0.4_f64)?;
    println!("probability = {probability}");
    Ok(())
}
```

```python
import pyrmathspecial as special

probability = special.beta_inc(2.0, 3.0, 0.4)
print(f"probability = {probability:.17g}")
```

```text
probability = 0.5248
```

The model assigns 52.48 percent of its probability below `x = 0.4`.
