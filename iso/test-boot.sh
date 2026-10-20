#!/bin/sh
# Automatische opstarttest: start de ISO in QEMU (zonder scherm) en maakt
# op vaste momenten schermafbeeldingen.
#
#   ./iso/test-boot.sh iso/out/arnet-os-0.1-amd64.hybrid.iso [bios|uefi] [uitvoermap]
#
# Vereist: qemu-system-x86, ovmf (voor uefi), imagemagick.
set -e

ISO="$1"
MODE="${2:-bios}"
OUT="${3:-iso/out/screenshots-$MODE}"
# Momenten (seconden na start) voor schermafbeeldingen; ruim, want zonder KVM is QEMU traag.
SHOTS="${SHOTS:-20 120 300 600 900}"

[ -f "$ISO" ] || { echo "Gebruik: $0 <iso> [bios|uefi] [uitvoermap]" >&2; exit 1; }
mkdir -p "$OUT"
MON="$OUT/monitor.sock"
rm -f "$MON"

ACCEL="-accel tcg"
[ -e /dev/kvm ] && ACCEL="-accel kvm"
FW=""
if [ "$MODE" = "uefi" ]; then
	cp /usr/share/OVMF/OVMF_VARS_4M.fd "$OUT/vars.fd"
	FW="-drive if=pflash,format=raw,readonly=on,file=/usr/share/OVMF/OVMF_CODE_4M.fd -drive if=pflash,format=raw,file=$OUT/vars.fd"
fi

# shellcheck disable=SC2086
qemu-system-x86_64 $ACCEL -machine q35 -cpu max -smp 4 -m 4096 $FW \
	-cdrom "$ISO" -boot d -vga virtio -display none \
	-nic user,model=virtio-net-pci \
	-monitor "unix:$MON,server,nowait" &
QEMU=$!
trap 'kill $QEMU 2>/dev/null || true' EXIT

start=$(date +%s)
for t in $SHOTS; do
	while [ $(( $(date +%s) - start )) -lt "$t" ]; do sleep 2; done
	echo "screendump $OUT/shot-${t}s.ppm" | python3 -c '
import socket, sys
s = socket.socket(socket.AF_UNIX); s.connect(sys.argv[1]); s.recv(4096)
s.sendall(sys.stdin.read().encode() + b"\n"); import time; time.sleep(2); s.close()' "$MON"
	convert "$OUT/shot-${t}s.ppm" "$OUT/shot-${t}s.png" && rm -f "$OUT/shot-${t}s.ppm"
	echo "Schermafbeelding: $OUT/shot-${t}s.png"
done
