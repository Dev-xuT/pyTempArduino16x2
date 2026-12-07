#!/usr/bin/env python3
"""Send CPU/GPU temperature values to the Arduino fan controller."""

import argparse
import time

import psutil
import serial


def sensor_ids():
    temperatures = psutil.sensors_temperatures() or {}

    return [
        f"{name}:{index}"
        for name, readings in temperatures.items()
        for index, _ in enumerate(readings)
    ]


def read_sensor(sensor_id):
    try:
        name, index_text = sensor_id.rsplit(":", 1)
        index = int(index_text)
    except (AttributeError, ValueError) as exc:
        raise ValueError(
            f"ID de sensor inválido: {sensor_id!r}"
        ) from exc

    readings = (
        psutil.sensors_temperatures() or {}
    ).get(name)

    if (
        readings is None
        or index < 0
        or index >= len(readings)
        or readings[index].current is None
    ):
        raise RuntimeError(f"Sensor indisponível: {sensor_id}")

    return float(readings[index].current)


def map_pwm(temperature, minimum, maximum):
    if maximum <= minimum:
        raise ValueError("A temperatura máxima deve exceder a mínima")

    value = int(
        (temperature - minimum)
        * (255 - 50)
        / (maximum - minimum)
        + 50
    )

    return max(50, min(255, value))


def main():
    parser = argparse.ArgumentParser(
        description=__doc__
    )

    parser.add_argument(
        "--port",
        default="/dev/ttyUSB0",
        help="porta serial do Arduino",
    )
    parser.add_argument("--cpu-sensor")
    parser.add_argument("--gpu-sensor")
    parser.add_argument(
        "--temp-min",
        type=float,
        default=40.0,
    )
    parser.add_argument(
        "--temp-max",
        type=float,
        default=80.0,
    )
    parser.add_argument(
        "--interval",
        type=float,
        default=2.0,
    )

    args = parser.parse_args()

    if args.temp_min >= args.temp_max:
        parser.error(
            "--temp-min deve ser menor que --temp-max"
        )

    if args.interval <= 0:
        parser.error(
            "--interval deve ser maior que zero"
        )

    ids = sensor_ids()

    cpu_sensor = (
        args.cpu_sensor
        or (ids[3] if len(ids) > 3 else "")
    )
    gpu_sensor = (
        args.gpu_sensor
        or (ids[2] if len(ids) > 2 else "")
    )

    if not cpu_sensor or not gpu_sensor:
        parser.error(
            "Sensores insuficientes; "
            "selecione CPU e GPU na interface"
        )

    print(
        f"Conectando ao Arduino em {args.port}...",
        flush=True,
    )

    with serial.Serial(
        args.port,
        9600,
        timeout=2,
    ) as arduino:
        time.sleep(2)

        while True:
            cpu_temperature = read_sensor(cpu_sensor)
            gpu_temperature = read_sensor(gpu_sensor)

            pwm_cpu = map_pwm(
                cpu_temperature,
                args.temp_min,
                args.temp_max,
            )

            pwm_case = map_pwm(
                max(cpu_temperature, gpu_temperature),
                args.temp_min,
                args.temp_max,
            )

            message = (
                f"pwmCPU = {pwm_cpu}\n"
                f"pwmCAS = {pwm_case}\n"
            )

            arduino.write(message.encode("ascii"))

            print(
                f"CPU {cpu_temperature:.1f}°C | "
                f"GPU {gpu_temperature:.1f}°C | "
                f"{message.strip().replace(chr(10), ', ')}",
                flush=True,
            )

            time.sleep(args.interval)


if __name__ == "__main__":
    main()
