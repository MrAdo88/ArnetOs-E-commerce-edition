#!/bin/sh
# Start een ARNET-ISO in QEMU (met KVM) en maakt schermafbeeldingen van de live-sessie.
#   tools/vm-test.sh <iso> <bios|uefi> <uitvoermap>
set -e
ISO="$1"; MODE="$2"; OUT="$3"
mkdir -p "$OUT"
FW=""
if [ "$MODE" = "uefi" ]; then
	cp /usr/share/OVMF/OVMF_VARS_4M.fd "$OUT/vars.fd"
	FW="-drive if=pflash,format=raw,readonly=on,file=/usr/share/OVMF/OVMF_CODE_4M.fd -drive if=pflash,format=raw,file=$OUT/vars.fd"
fi
MON="$OUT/monitor.sock"
# shellcheck disable=SC2086
qemu-system-x86_64 -accel kvm -cpu host -smp 4 -m 6144 $FW \
	-cdrom "$ISO" -boot d -vga virtio -display none \
	-monitor "unix:$MON,server,nowait" -serial "file:$OUT/serial.log" \
	-nic user,model=virtio-net-pci &
QPID=$!
shot() { echo "screendump $OUT/$1.ppm" | socat - "UNIX-CONNECT:$MON" >/dev/null 2>&1 || true; sleep 1; convert "$OUT/$1.ppm" "$OUT/$1.png" 2>/dev/null && rm -f "$OUT/$1.ppm"; }
T=0
for at in 15 45 90 150 240; do
	sleep $((at - T)); T=$at
	shot "t$at"
done
kill $QPID || true
ls -la "$OUT"
