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
PORT="${PORT:-45454}"

ACCEL="-accel tcg"
[ -e /dev/kvm ] && ACCEL="-accel kvm"
FW=""
if [ "$MODE" = "uefi" ]; then
	cp /usr/share/OVMF/OVMF_VARS_4M.fd "$OUT/vars.fd"
	FW="-drive if=pflash,format=raw,readonly=on,file=/usr/share/OVMF/OVMF_CODE_4M.fd -drive if=pflash,format=raw,file=$OUT/vars.fd"
fi

# shellcheck disable=SC2086
# Zonder KVM: eenvoudige CPU (x86-64-v2). Met '-cpu max' crasht llvmpipe (software-3D)
# op instructies die QEMU's emulator niet goed nabootst.
CPU="-cpu qemu64,+ssse3,+sse4.1,+sse4.2,+popcnt,+cx16"
[ -e /dev/kvm ] && CPU="-cpu host"
qemu-system-x86_64 $ACCEL -machine q35 $CPU -smp 4 -m 6144 $FW \
	-cdrom "$ISO" -boot d -vga virtio -display none \
	-nic user,model=virtio-net-pci \
	-monitor "tcp:127.0.0.1:$PORT,server,nowait" &
QEMU=$!
trap 'kill $QEMU 2>/dev/null || true' EXIT

monitor() {
	echo "$1" | python3 -c '
import socket, sys, time
s = socket.create_connection(("127.0.0.1", int(sys.argv[1]))); s.recv(4096)
s.sendall(sys.stdin.read().encode() + b"\n"); time.sleep(2); s.close()' "$PORT"
}

start=$(date +%s)
# Bootmenu: na 10 seconden op Enter drukken ('ARNET OS starten'). ENTER=0 om het menu
# zelf te laten aftellen.
if [ "${ENTER:-1}" = 1 ]; then
	sleep 10
	monitor "sendkey ret"
fi

for t in $SHOTS; do
	while [ $(( $(date +%s) - start )) -lt "$t" ]; do
		kill -0 $QEMU 2>/dev/null || { echo "Fout: QEMU is onverwacht gestopt." >&2; exit 1; }
		sleep 2
	done
	monitor "screendump $OUT/shot-${t}s.ppm"
	convert "$OUT/shot-${t}s.ppm" "$OUT/shot-${t}s.png" && rm -f "$OUT/shot-${t}s.ppm"
	echo "Schermafbeelding: $OUT/shot-${t}s.png"
done
