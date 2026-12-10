use std::hint::black_box;
use std::time::{Duration, Instant};

fn main() {
    println!("indicator,rows,period,input,median_us,p10_us,p90_us");
    for rows in [246, 10_000, 100_000] {
        for input in ["dense", "gaps", "flat"] {
            let close: Vec<_> = (0..rows)
                .map(|i| {
                    if input == "gaps" && i % 97 == 0 {
                        None
                    } else if input == "flat" && i % 256 >= 64 {
                        Some(1000.0)
                    } else {
                        Some(1000.0 + (i % 51) as f64 * 0.5 + i as f64 * 0.001)
                    }
                })
                .collect();
            let high: Vec<_> = close
                .iter()
                .enumerate()
                .map(|(i, v)| v.map(|v| v + f64::from(input != "flat" || i % 256 < 64)))
                .collect();
            let low: Vec<_> = close
                .iter()
                .enumerate()
                .map(|(i, v)| v.map(|v| v - f64::from(input != "flat" || i % 256 < 64)))
                .collect();
            let volume = vec![Some(10_000.0); rows];

            for period in [2, 20, 120] {
                if period != 2 {
                    measure("bband", rows, period, input, || {
                        black_box(techr_core::bband(black_box(&close), period, Some(2.0)));
                    });
                }
                measure("cci", rows, period, input, || {
                    black_box(techr_core::cci_line(black_box(&high), &low, &close, period));
                });
            }
            measure("eom", rows, 14, input, || {
                black_box(techr_core::eom(
                    black_box(&high),
                    &low,
                    &volume,
                    14,
                    3,
                    10_000.0,
                ));
            });
            measure("ultosc", rows, 28, input, || {
                black_box(techr_core::ultosc(
                    black_box(&high),
                    &low,
                    &close,
                    7,
                    14,
                    28,
                ));
            });
        }
    }
}

fn measure(name: &str, rows: usize, period: usize, input: &str, mut run: impl FnMut()) {
    let mut samples = Vec::with_capacity(15);
    for sample in 0..18 {
        let start = Instant::now();
        let mut iterations = 0;
        while start.elapsed() < Duration::from_millis(10) {
            run();
            iterations += 1;
        }
        if sample >= 3 {
            samples.push(start.elapsed().as_secs_f64() * 1e6 / iterations as f64);
        }
    }
    samples.sort_unstable_by(f64::total_cmp);
    println!(
        "{name},{rows},{period},{input},{:.3},{:.3},{:.3}",
        samples[7], samples[1], samples[13]
    );
}
