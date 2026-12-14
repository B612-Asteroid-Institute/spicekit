# Benchmark results

spicekit vs CSpice, side-by-side on matched inputs.

- Commit: `ee3d3255b029e73b94fd15c7abf718c26e442822`
- Runner: `Linux` (`x86_64`)
- Generated: 2026-12-14 20:23:17 UTC
- Source: `cargo run --release --bin spicekit-bench`

Speedup = cspice / spicekit (higher is better for spicekit).

| op | case | n | cspice p50 (µs) | spicekit p50 (µs) | speedup p50 | cspice p95 (µs) | spicekit p95 (µs) | speedup p95 |
|---|---|---:|---:|---:|---:|---:|---:|---:|
| spkez_batch | sun_wrt_ssb_j2000 | 1 | 0.73 | 0.10 | 7.31x | 1.19 | 0.16 | 7.45x |
| spkez_batch | sun_wrt_ssb_j2000 | 100 | 42.59 | 3.65 | 11.69x | 95.77 | 3.68 | 26.05x |
| spkez_batch | sun_wrt_ssb_j2000 | 1000 | 424.77 | 35.81 | 11.86x | 441.39 | 41.05 | 10.75x |
| spkez_batch | sun_wrt_ssb_j2000 | 10000 | 4103.92 | 358.61 | 11.44x | 4426.51 | 379.57 | 11.66x |
| spkez_batch | sun_wrt_ssb_ecliptic | 1 | 0.67 | 0.11 | 6.10x | 0.78 | 0.12 | 6.45x |
| spkez_batch | sun_wrt_ssb_ecliptic | 100 | 43.78 | 3.85 | 11.38x | 65.16 | 3.87 | 16.85x |
| spkez_batch | sun_wrt_ssb_ecliptic | 1000 | 431.64 | 37.67 | 11.46x | 436.75 | 37.75 | 11.57x |
| spkez_batch | sun_wrt_ssb_ecliptic | 10000 | 4407.58 | 377.38 | 11.68x | 4722.25 | 384.58 | 12.28x |
| spkez_batch | earth_wrt_sun_ecliptic | 1 | 1.14 | 0.20 | 5.71x | 1.89 | 0.21 | 8.97x |
| spkez_batch | earth_wrt_sun_ecliptic | 100 | 498.95 | 15.94 | 31.29x | 512.72 | 15.97 | 32.10x |
| spkez_batch | earth_wrt_sun_ecliptic | 1000 | 1726.61 | 158.45 | 10.90x | 1814.11 | 206.83 | 8.77x |
| spkez_batch | earth_wrt_sun_ecliptic | 10000 | 13623.18 | 1655.13 | 8.23x | 13957.46 | 1708.79 | 8.17x |
| spkez_batch | moon_wrt_earth_j2000 | 1 | 1.55 | 0.16 | 9.71x | 1.64 | 0.18 | 9.07x |
| spkez_batch | moon_wrt_earth_j2000 | 100 | 729.36 | 13.23 | 55.13x | 732.69 | 19.40 | 37.77x |
| spkez_batch | moon_wrt_earth_j2000 | 1000 | 2086.85 | 123.28 | 16.93x | 2168.30 | 129.84 | 16.70x |
| spkez_batch | moon_wrt_earth_j2000 | 10000 | 14939.87 | 1278.65 | 11.68x | 15821.76 | 1749.15 | 9.05x |
| spkez_batch | moon_wrt_earth_itrf93 | 1 | 3.81 | 0.41 | 9.26x | 4.15 | 0.48 | 8.62x |
| spkez_batch | moon_wrt_earth_itrf93 | 100 | 1155.69 | 26.56 | 43.51x | 1172.80 | 26.86 | 43.66x |
| spkez_batch | moon_wrt_earth_itrf93 | 1000 | 4634.58 | 260.21 | 17.81x | 4833.73 | 270.55 | 17.87x |
| spkez_batch | moon_wrt_earth_itrf93 | 10000 | 26378.95 | 2634.36 | 10.01x | 26899.71 | 2686.72 | 10.01x |
| spkez_batch | mars_bc_wrt_sun_j2000 | 1 | 1.24 | 0.19 | 6.53x | 1.77 | 0.20 | 8.82x |
| spkez_batch | mars_bc_wrt_sun_j2000 | 100 | 87.04 | 10.84 | 8.03x | 103.96 | 10.87 | 9.57x |
| spkez_batch | mars_bc_wrt_sun_j2000 | 1000 | 849.45 | 107.36 | 7.91x | 875.82 | 113.02 | 7.75x |
| spkez_batch | mars_bc_wrt_sun_j2000 | 10000 | 8418.07 | 1083.71 | 7.77x | 8550.10 | 1123.79 | 7.61x |
| spkez_batch | saturn_bc_wrt_sun_j2000 | 1 | 0.78 | 0.17 | 4.59x | 0.86 | 0.38 | 2.26x |
| spkez_batch | saturn_bc_wrt_sun_j2000 | 100 | 79.59 | 10.14 | 7.85x | 143.75 | 10.16 | 14.15x |
| spkez_batch | saturn_bc_wrt_sun_j2000 | 1000 | 789.15 | 101.04 | 7.81x | 801.81 | 106.43 | 7.53x |
| spkez_batch | saturn_bc_wrt_sun_j2000 | 10000 | 7860.49 | 1022.05 | 7.69x | 7988.36 | 1092.39 | 7.31x |
| pxform_batch | ITRF93->J2000 | 1 | 0.97 | 0.22 | 4.40x | 1.16 | 0.43 | 2.70x |
| sxform_batch | ITRF93->J2000 | 1 | 1.87 | 0.21 | 8.92x | 1.95 | 0.24 | 8.14x |
| pxform_batch | ITRF93->J2000 | 100 | 414.58 | 13.55 | 30.59x | 436.71 | 14.21 | 30.73x |
| sxform_batch | ITRF93->J2000 | 100 | 426.53 | 13.11 | 32.53x | 471.53 | 13.26 | 35.56x |
| pxform_batch | ITRF93->J2000 | 1000 | 2655.96 | 136.88 | 19.40x | 2691.60 | 144.99 | 18.56x |
| sxform_batch | ITRF93->J2000 | 1000 | 2723.55 | 132.09 | 20.62x | 2860.04 | 139.15 | 20.55x |
| pxform_batch | ITRF93->J2000 | 10000 | 12953.34 | 1377.61 | 9.40x | 19617.37 | 1391.80 | 14.09x |
| sxform_batch | ITRF93->J2000 | 10000 | 13747.73 | 1296.89 | 10.60x | 14513.40 | 1351.84 | 10.74x |
| pxform_batch | J2000->ITRF93 | 1 | 1.77 | 0.19 | 9.28x | 3.56 | 0.24 | 14.81x |
| sxform_batch | J2000->ITRF93 | 1 | 2.01 | 0.19 | 10.59x | 2.32 | 1.52 | 1.53x |
| pxform_batch | J2000->ITRF93 | 100 | 426.71 | 13.39 | 31.87x | 436.95 | 13.65 | 32.01x |
| sxform_batch | J2000->ITRF93 | 100 | 440.79 | 12.94 | 34.06x | 449.06 | 13.05 | 34.41x |
| pxform_batch | J2000->ITRF93 | 1000 | 2705.64 | 135.31 | 20.00x | 2828.37 | 144.02 | 19.64x |
| sxform_batch | J2000->ITRF93 | 1000 | 2887.01 | 132.85 | 21.73x | 2953.52 | 140.88 | 20.96x |
| pxform_batch | J2000->ITRF93 | 10000 | 13051.68 | 1352.35 | 9.65x | 13484.83 | 1366.07 | 9.87x |
| sxform_batch | J2000->ITRF93 | 10000 | 14228.92 | 1298.99 | 10.95x | 14823.12 | 1311.58 | 11.30x |
| pxform_batch | ITRF93->ECLIPJ2000 | 1 | 1.18 | 0.21 | 5.63x | 3.58 | 0.38 | 9.43x |
| sxform_batch | ITRF93->ECLIPJ2000 | 1 | 2.13 | 0.19 | 11.23x | 2.41 | 0.23 | 10.49x |
| pxform_batch | ITRF93->ECLIPJ2000 | 100 | 438.08 | 13.46 | 32.55x | 444.48 | 13.61 | 32.66x |
| sxform_batch | ITRF93->ECLIPJ2000 | 100 | 451.53 | 13.02 | 34.68x | 464.80 | 18.74 | 24.81x |
| pxform_batch | ITRF93->ECLIPJ2000 | 1000 | 2873.40 | 144.25 | 19.92x | 2918.91 | 155.82 | 18.73x |
| sxform_batch | ITRF93->ECLIPJ2000 | 1000 | 3065.20 | 132.17 | 23.19x | 3181.28 | 153.73 | 20.69x |
| pxform_batch | ITRF93->ECLIPJ2000 | 10000 | 14641.41 | 1366.70 | 10.71x | 23009.16 | 1456.85 | 15.79x |
| sxform_batch | ITRF93->ECLIPJ2000 | 10000 | 16002.72 | 1323.00 | 12.10x | 17221.68 | 1511.27 | 11.40x |
| pxform_batch | ECLIPJ2000->ITRF93 | 1 | 2.10 | 0.20 | 10.46x | 2.59 | 0.25 | 10.38x |
| sxform_batch | ECLIPJ2000->ITRF93 | 1 | 2.40 | 0.16 | 15.02x | 2.77 | 0.21 | 13.21x |
| pxform_batch | ECLIPJ2000->ITRF93 | 100 | 436.28 | 13.53 | 32.25x | 453.49 | 13.78 | 32.91x |
| sxform_batch | ECLIPJ2000->ITRF93 | 100 | 457.67 | 13.00 | 35.21x | 654.01 | 13.19 | 49.58x |
| pxform_batch | ECLIPJ2000->ITRF93 | 1000 | 2903.11 | 137.55 | 21.11x | 3368.06 | 144.68 | 23.28x |
| sxform_batch | ECLIPJ2000->ITRF93 | 1000 | 3088.61 | 131.65 | 23.46x | 3489.95 | 140.20 | 24.89x |
| pxform_batch | ECLIPJ2000->ITRF93 | 10000 | 14503.62 | 1363.74 | 10.64x | 16177.26 | 1377.47 | 11.74x |
| sxform_batch | ECLIPJ2000->ITRF93 | 10000 | 16256.01 | 1327.26 | 12.25x | 16928.78 | 1352.50 | 12.52x |
| pool_sxform_batch | eop_1_file | 1 | 1.19 | 0.24 | 4.97x | 1.36 | 0.37 | 3.67x |
| pool_sxform_batch | eop_1_file | 100 | 130.49 | 18.56 | 7.03x | 138.49 | 24.55 | 5.64x |
| pool_sxform_batch | eop_1_file | 1000 | 1333.95 | 184.64 | 7.22x | 1364.76 | 196.88 | 6.93x |
| pool_sxform_batch | eop_1_file | 10000 | 12659.49 | 1771.58 | 7.15x | 12916.32 | 1788.81 | 7.22x |
| pool_sxform_batch | eop_2_files | 1 | 1.23 | 0.24 | 5.13x | 1.40 | 0.32 | 4.37x |
| pool_sxform_batch | eop_2_files | 100 | 128.30 | 18.14 | 7.07x | 142.05 | 23.85 | 5.96x |
| pool_sxform_batch | eop_2_files | 1000 | 1279.28 | 178.99 | 7.15x | 1290.64 | 185.40 | 6.96x |
| pool_sxform_batch | eop_2_files | 10000 | 12701.04 | 1794.78 | 7.08x | 12831.39 | 1882.49 | 6.82x |
| pool_sxform_batch | eop_3_files | 1 | 1.16 | 0.25 | 4.65x | 1.32 | 0.33 | 3.99x |
| pool_sxform_batch | eop_3_files | 100 | 119.08 | 18.29 | 6.51x | 133.58 | 18.36 | 7.28x |
| pool_sxform_batch | eop_3_files | 1000 | 1196.75 | 182.94 | 6.54x | 1364.47 | 189.00 | 7.22x |
| pool_sxform_batch | eop_3_files | 10000 | 11681.23 | 1839.61 | 6.35x | 11998.93 | 1865.92 | 6.43x |
| pool_sxform_batch | eop_3_files_straddle | 1 | 1.74 | 0.28 | 6.20x | 1.86 | 0.36 | 5.16x |
| pool_sxform_batch | eop_3_files_straddle | 100 | 516.23 | 18.96 | 27.23x | 587.17 | 19.69 | 29.82x |
| pool_sxform_batch | eop_3_files_straddle | 1000 | 4805.00 | 200.98 | 23.91x | 5020.87 | 214.12 | 23.45x |
| pool_sxform_batch | eop_3_files_straddle | 10000 | 31556.39 | 2272.80 | 13.88x | 36912.29 | 2786.53 | 13.25x |
| pool_spkez_batch | de440_x1 | 1 | 0.88 | 0.18 | 4.87x | 0.99 | 0.27 | 3.67x |
| pool_spkez_batch | de440_x1 | 100 | 437.31 | 15.58 | 28.06x | 475.15 | 15.67 | 30.32x |
| pool_spkez_batch | de440_x1 | 1000 | 1443.12 | 156.13 | 9.24x | 1498.68 | 163.99 | 9.14x |
| pool_spkez_batch | de440_x1 | 10000 | 11315.91 | 1559.25 | 7.26x | 11462.77 | 1593.00 | 7.20x |
| pool_spkez_batch | de440_x2 | 1 | 0.74 | 0.20 | 3.70x | 0.82 | 0.22 | 3.71x |
| pool_spkez_batch | de440_x2 | 100 | 393.26 | 15.58 | 25.23x | 405.36 | 15.69 | 25.83x |
| pool_spkez_batch | de440_x2 | 1000 | 1232.41 | 152.13 | 8.10x | 2169.08 | 161.02 | 13.47x |
| pool_spkez_batch | de440_x2 | 10000 | 9419.28 | 1489.17 | 6.33x | 15211.61 | 1602.93 | 9.49x |
| pool_spkez_batch | de440_x3 | 1 | 0.72 | 0.18 | 3.98x | 0.83 | 0.20 | 4.15x |
| pool_spkez_batch | de440_x3 | 100 | 400.64 | 16.00 | 25.03x | 420.18 | 16.13 | 26.04x |
| pool_spkez_batch | de440_x3 | 1000 | 1279.27 | 153.35 | 8.34x | 1303.10 | 158.98 | 8.20x |
| pool_spkez_batch | de440_x3 | 10000 | 10206.45 | 1576.58 | 6.47x | 11234.91 | 1601.67 | 7.01x |
| bodn2c | SUN | 10000 | 1491.63 | 595.07 | 2.51x | 1548.80 | 630.19 | 2.46x |
| bodn2c | EARTH | 10000 | 1580.79 | 722.66 | 2.19x | 1600.97 | 728.35 | 2.20x |
| bodn2c | MARS BARYCENTER | 10000 | 2169.50 | 1360.19 | 1.59x | 2203.14 | 1428.63 | 1.54x |
| bodn2c | MOON | 10000 | 1514.37 | 675.18 | 2.24x | 1668.21 | 679.99 | 2.45x |
| bodn2c | JWST | 10000 | 1505.50 | 654.06 | 2.30x | 1534.20 | 656.67 | 2.34x |
| bodn2c | HST | 10000 | 1500.18 | 590.50 | 2.54x | 1555.03 | 596.76 | 2.61x |
| lsk_dtpool | DELTET/* | 50000 | 7726.03 | 11.60 | 666.15x | 8194.28 | 11.65 | 703.55x |
| lsk_gdpool | DELTET/* | 50000 | 15628.92 | 1258.08 | 12.42x | 16187.48 | 1266.75 | 12.78x |
| cnmfrm | EARTH | 10000 | 5499.71 | 784.72 | 7.01x | 5868.06 | 804.35 | 7.30x |
| cidfrm | EARTH(399) | 10000 | 8046.48 | 863.59 | 9.32x | 8215.36 | 890.95 | 9.22x |
| namfrm | ITRF93 | 10000 | 1525.02 | 106.88 | 14.27x | 1703.37 | 112.49 | 15.14x |
