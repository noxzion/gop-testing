Вывод текста с кириллицей в UEFI окружении используя Graphics Output Protocol (GOP).

### 1. Компиляция

```bash
cargo build --release --target x86_64-unknown-uefi

mkdir -p esp/EFI/BOOT

cp target/x86_64-unknown-uefi/release/uefi-test.efi esp/EFI/BOOT/BOOTX64.EFI
```

### 3. Запуск

```powershell
qemu-system-x86_64 -bios OVMF.fd -drive format=raw,file=fat:rw:esp -m 256M -net none -serial stdio
```

Поддерживает вывод кириллицы и латинницы.