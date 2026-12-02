## How to use this?

This program allows to compute the Morse height of three different complexes with two different algorithms: one computes all eager coupled filters, other computes all filters with cells sorted by dimension. Both algorithms calculate Morse height, count the amount of all constructed filters and measure the time the algorithm took.

Basic command to use:
```
cargo r --release name mode
```

Where `name` is one of the:
- `geometric_dunce_hat` which sets the complex to the from Example 3.7,
- `matrix_dunce_hat` which sets the complex to the from Example 4.7,
- `matrix_dunce_hat_squared` which sets the complex to the from Example 4.8.

And `mode` is one of the:
- `coupled` which uses algorithm using eager coupled filters,
- `dimsort` which uses algorithm using filters with cells sorted by dimension,
- `both` which uses both algorithms and compares their results,
- `verify` which calculates the height of the filters in the article.

Command that shows this instruction in terminal is:
```
cargo r --release
```
