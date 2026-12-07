#!/usr/bin/env python3
"""List Linux temperature sensors for the Rust UI."""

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
    parser = argparse.ArgumentParser(
        description="Lista sensores de temperatura do sistema."
    )
    parser.add_argument(
        "--json",
        action="store_true",
        help="gera JSON para a interface Rust",
    )

    args = parser.parse_args()
    sensors = get_sensors()

    if args.json:
        print(json.dumps(sensors))
        return

    for sensor in sensors:
        print(
            f'{sensor["id"]}: '
            f'{sensor["name"]} / '
            f'{sensor["label"]}: '
            f'{sensor["current"]}°C'
        )


if __name__ == "__main__":
    main()
