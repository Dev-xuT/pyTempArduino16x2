#!/usr/bin/python3

import argparse
import time

import psutil
import serial


def map_value(value, in_min, in_max, out_min, out_max):
    """Map a value from a temperature range to a PWM range."""
    return (value - in_min) * (out_max - out_min) / (in_max - in_min) + out_min


def read_sensor(sensor_id):
    """Read a sensor using the ``name:index`` ID produced by SensorList.py."""
    if not sensor_id or ":" not in sensor_id:
        raise ValueError(f"ID de sensor inválido: {sensor_id!r}")
    sensor_name, index_text = sensor_id.rsplit(":", 1)
    try:
        index = int(index_text)
    except ValueError as exc:
        raise ValueError(f"Índice de sensor inválido: {sensor_id!r}") from exc
    readings = (psutil.sensors_temperatures() or {}).get(sensor_name)
    if readings is None or index < 0 or index >= len(readings):
        raise RuntimeError(f"Sensor não encontrado: {sensor_id}")
    current = readings[index].current
    if current is None:
        raise RuntimeError(f"Sensor sem leitura atual: {sensor_id}")
    return float(current)


def main():
    parser = argparse.ArgumentParser(description="Envia temperaturas e PWM ao Arduino.")
    parser.add_argument("--port", default="/dev/ttyUSB0", help="porta serial do Arduino")
    parser.add_argument("--cpu-sensor", help="ID do sensor de CPU, conforme SensorList.py")
    parser.add_argument("--gpu-sensor", help="ID do sensor de GPU, conforme SensorList.py")
    parser.add_argument("--temp-min", type=float, default=40.0, help="temperatura mínima da faixa de PWM")
    parser.add_argument("--temp-max", type=float, default=80.0, help="temperatura máxima da faixa de PWM")
    parser.add_argument("--interval", type=float, default=2.0, help="intervalo entre atualizações, em segundos")
    args = parser.parse_args()

    if args.temp_min >= args.temp_max:
        parser.error("--temp-min deve ser menor que --temp-max")
    if args.interval <= 0:
        parser.error("--interval deve ser maior que zero")

    temperatures = psutil.sensors_temperatures() or {}
    sensor_ids = [f"{name}:{index}" for name, readings in temperatures.items() for index, _ in enumerate(readings)]
    # Keep the old script's default choices for users running it without the UI.
    cpu_sensor = args.cpu_sensor or (sensor_ids[3] if len(sensor_ids) > 3 else "")
    gpu_sensor = args.gpu_sensor or (sensor_ids[2] if len(sensor_ids) > 2 else "")
    if not cpu_sensor or not gpu_sensor:
        raise RuntimeError("Sensores insuficientes. Execute SensorList.py e informe --cpu-sensor/--gpu-sensor.")

    print(f"Conectando ao Arduino em {args.port}...", flush=True)
    with serial.Serial(args.port, 9600, timeout=2) as arduino:
        # Arduino resets when its serial connection is opened.
        time.sleep(2)
        while True:
            temp_cpu = read_sensor(cpu_sensor)
            temp_gpu = read_sensor(gpu_sensor)
            max_temp = max(temp_cpu, temp_gpu)

            pwm_cpu = int(map_value(temp_cpu, args.temp_min, args.temp_max, 50, 255))
            pwm_cpu = max(50, min(255, pwm_cpu))
            pwm_case = int(map_value(max_temp, args.temp_min, args.temp_max, 50, 255))
            pwm_case = max(50, min(255, pwm_case))

            message = f"pwmCPU = {pwm_cpu}\npwmCAS = {pwm_case}\n"
            arduino.write(message.encode("ascii"))
            print(f"CPU {temp_cpu:.1f}°C | GPU {temp_gpu:.1f}°C | {message.strip().replace(chr(10), ', ')}", flush=True)
            time.sleep(args.interval)


if __name__ == "__main__":
    main()
