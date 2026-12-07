#!/usr/bin/env python3
"""List temperature sensors provided by psutil.

Use --json for machine-readable output consumed by the Rust desktop UI.
Sensor IDs have the form ``sensor-name:index`` and remain consistent with the
controller script's sensor selection.
"""

import argparse
import json
import psutil


def get_sensors():
    result = []
    temperatures = psutil.sensors_temperatures() or {}
    for sensor_name, readings in temperatures.items():
        for index, reading in enumerate(readings):
            result.append({
                "id": f"{sensor_name}:{index}",
                "name": sensor_name,
                "label": reading.label or "",
                "current": reading.current,
            })
    return result


def main():
    parser = argparse.ArgumentParser(description="Lista sensores de temperatura detectados por psutil.")
    parser.add_argument("--json", action="store_true", help="imprime os sensores em JSON")
    args = parser.parse_args()
    sensors = get_sensors()
    if args.json:
        print(json.dumps(sensors))
        return
    print("Sensores disponíveis:")
    print("-" * 50)
    for index, sensor in enumerate(sensors):
        current = "indisponível" if sensor["current"] is None else f'{sensor["current"]}°C'
        print(f'{index}: {sensor["name"]} / {sensor["label"] or "sensor"}: {current} (ID: {sensor["id"]})')
    print("-" * 50)


if __name__ == "__main__":
    main()
