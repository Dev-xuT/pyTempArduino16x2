

## Rust desktop interface

A desktop interface is available in `rust-ui/`. It runs the existing Python controller (the Python code is not converted to Rust) and provides controls for the Arduino serial port, CPU and GPU temperature sensors from `SensorList.py`, the temperature-to-PWM range, and update interval. The output and errors from the Python process are shown in the window. Closing the interface terminates its managed Python process.

On Linux, install Python dependencies and run the interface from the repository root:

```bash
python3 -m pip install psutil pyserial
cd rust-ui
cargo run --release
```

If needed, change the Python executable or script paths in the interface. The default script paths assume the application is started from the `rust-ui` directory. Sensor discovery uses `psutil.sensors_temperatures()`, so the available sensor list depends on the system's hardware and Linux sensor configuration. Select the correct CPU/GPU sensors and verify the Arduino PWM/fan safety configuration before starting.
