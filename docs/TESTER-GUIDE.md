# Freally OS tester guide (v0.8.0)

Private: for the people invited to test. Please don't share the image or this guide.

Thank you for testing. Freally OS is a new operating system, written from the first instruction up. This build runs in a virtual machine; it never touches your computer's own disks.

## What you need

- The image: `Freally-OS-v0.8.0-tester.img` (about 1.1 GB long, sparse: it takes a fraction of that on disk). Check it first: its SHA-256 is in `SHA256SUMS.txt` beside it.
  - Windows: `certutil -hashfile Freally-OS-v0.8.0-tester.img SHA256`
  - macOS: `shasum -a 256 Freally-OS-v0.8.0-tester.img`
  - Linux: `sha256sum Freally-OS-v0.8.0-tester.img`
- One of QEMU, VirtualBox (7.0 or later) or VMware Workstation Player (17 or later).
- 4 GB of memory for the machine, 2 or more CPUs.

**Make the disk bigger first** (8 GB is plenty). At its first start Freally OS grows its data partition to fill whatever disk it's given. Each section below says how.

The machine needs: **UEFI on**, the disk on an **NVMe** controller, a **PS/2** keyboard and mouse (the default in all three), 4 GB of memory, 2+ CPUs, and no network (it can't use one yet).

## QEMU (Linux, Windows, macOS)

You need QEMU 8 or later and its UEFI firmware (OVMF; on Windows and macOS it comes with QEMU as `edk2-x86_64-code.fd`).

Linux:

```sh
cp Freally-OS-v0.8.0-tester.img freally.img
qemu-img resize -f raw freally.img 8G
cp /usr/share/OVMF/OVMF_VARS_4M.fd freally-vars.fd
qemu-system-x86_64 -machine q35 -accel kvm -cpu host -m 4096 -smp 2 \
  -drive if=pflash,format=raw,unit=0,readonly=on,file=/usr/share/OVMF/OVMF_CODE_4M.fd \
  -drive if=pflash,format=raw,unit=1,file=freally-vars.fd \
  -drive if=none,id=disk,format=raw,file=freally.img -device nvme,serial=FREALLY,drive=disk \
  -nic none
```

Windows (PowerShell, QEMU installed in `C:\Program Files\qemu`):

```powershell
Copy-Item Freally-OS-v0.8.0-tester.img freally.img
& "C:\Program Files\qemu\qemu-img.exe" resize -f raw freally.img 8G
& "C:\Program Files\qemu\qemu-system-x86_64.exe" -machine q35 -accel whpx -cpu max -m 4096 -smp 2 `
  -bios "C:\Program Files\qemu\share\edk2-x86_64-code.fd" `
  -drive if=none,id=disk,format=raw,file=freally.img -device nvme,serial=FREALLY,drive=disk -nic none
```

(If `-accel whpx` refuses, turn on *Windows Hypervisor Platform* in *Turn Windows features on or off*, or use `-accel tcg`, which is slow.)

macOS (Intel): as Linux, with `-accel hvf` and the firmware from your QEMU's `share` folder. On Apple silicon, QEMU emulates x86-64 (`-accel tcg -cpu max`): it works, slowly.

## VirtualBox

1. Turn the image into VirtualBox's disk format and make it bigger:

   ```sh
   VBoxManage convertfromraw Freally-OS-v0.8.0-tester.img freally.vdi --format VDI
   VBoxManage modifymedium disk freally.vdi --resize 8192
   ```

2. *New*: name *Freally OS*, type *Other*, version *Other/Unknown (64-bit)*. Don't add a disk yet.
3. *Settings*:
   - *System ▸ Motherboard*: **Enable EFI** on; chipset **ICH9**; pointing device **PS/2 Mouse**; 4096 MB.
   - *System ▸ Processor*: 2 CPUs. **On a Windows PC with Hyper-V on** (WSL 2, Docker Desktop and Windows Sandbox turn it on; VirtualBox then shows a green turtle in its status bar), use **1 CPU**: VirtualBox's firmware there stops at a black window while it starts a second CPU, before Freally OS runs.
   - *System ▸ Acceleration*: **Paravirtualization Interface: Minimal**. It tells Freally OS the processor's clock speed; without it VirtualBox's emulated timers can't be measured and the clock runs wrong.
   - *Storage*: add an **NVMe** controller and attach `freally.vdi` to it (remove the SATA/IDE ones).
   - *Network*: untick *Enable Network Adapter*.
   - *Display*: 128 MB of video memory, graphics controller **VMSVGA**.
4. Start it.

   From a command line, steps 2–3 are:

   ```sh
   VBoxManage createvm --name "Freally OS" --ostype Other_64 --register
   VBoxManage modifyvm "Freally OS" --firmware efi --chipset ich9 --mouse ps2 --keyboard ps2 --memory 4096 --cpus 2 --paravirtprovider minimal --nic1 none --graphicscontroller vmsvga --vram 128
   VBoxManage storagectl "Freally OS" --name NVMe --add pcie --controller NVMe
   VBoxManage storageattach "Freally OS" --storagectl NVMe --port 0 --device 0 --type hdd --medium freally.vdi
   ```

## VMware Workstation Player

1. Turn the image into a VMware disk (with QEMU's `qemu-img`) and make it bigger:

   ```sh
   qemu-img convert -f raw -O vmdk Freally-OS-v0.8.0-tester.img freally.vmdk
   qemu-img resize freally.vmdk 8G
   ```

2. *Create a New Virtual Machine* ▸ *I will install the operating system later* ▸ *Other* ▸ *Other 64-bit*. Any disk; you'll replace it.
3. Close Player and open the machine's `.vmx` file in a text editor. Make sure these lines are there (change or add them):

   ```
   firmware = "efi"
   memsize = "4096"
   numvcpus = "2"
   nvme0.present = "TRUE"
   nvme0:0.present = "TRUE"
   nvme0:0.fileName = "freally.vmdk"
   ethernet0.present = "FALSE"
   ```

   and remove any `scsi0:0` or `sata0:0` lines for the old disk. Put `freally.vmdk` in the machine's folder.
4. Start it.

## What happens at the first start

1. The Freally title, then the desktop's ground.
2. **Welcome**: make the account that owns this computer (your name, a username, a password of 8 characters or more). Its home is encrypted with a key only your password unlocks.
3. Your desktop.

## What works

- **The desktop**: the Rack at the foot (Super opens the launcher; type to find an app).
- **Terminal** with Freally Shell (`help` lists every command).
- **Monitor**: every process and what it does, the boot timeline, the log, the devices, what crashed.
- **Settings**: your look (theme, background, scale, clock, screensaver), your account (password, export, import, more accounts), **Update**, **Hardware report**, About.
- **Files**: your home, folders, copy and move (with a window for every copy, pause and verify), the bin.
- **Calculator**: exact decimals (0.1 + 0.2 is 0.3), standard and scientific.
- **Updates from a file**, which you can always undo (*Switch back*), and a broken one undoes itself.

What it can't do yet: the network, sound, USB, printing, a browser. Freally OS sends nothing anywhere: there's no telemetry, and this build has no network at all.

## The three questions

Please answer these, even if it didn't start:

1. **Did it reach the desktop?** (If not: what was the last thing you saw? A photo of the screen helps.)
2. **What three apps would you need before switching to it?**
3. **What surprised you?**

## Sending a hardware report (if you choose)

It's text you can read before you send it, and it's only sent if you send it:

1. *Settings ▸ Hardware report ▸ Save it to a file* puts it in Home ▸ Exports ▸ `hardware-report.txt` (open it in the Terminal with `cat`). The virtual machine can't share a clipboard with your computer yet, so copy it out by hand, or photograph the screen.
2. Reply to the email that brought you this guide, with your three answers and, if you want, the report (paste it in, or attach a photo of the screen).

The report says what the virtual machine is (the processor's name and features, memory, the virtual devices, the display mode, how long the boot took) and which Freally OS version. It holds no names, files or passwords.

## If something goes wrong

- **It stops on a screen that says the image was refused**: the download is damaged. Check its SHA-256 against `SHA256SUMS.txt` and download it again.
- **A black screen**: check UEFI is on and the disk is on the NVMe controller.
- **No keyboard or mouse**: the machine needs PS/2 input (VirtualBox: *PS/2 Mouse*).
- **The desktop comes up with no Welcome screen, and the bar along the foot says *Nothing you make here is kept***: Freally OS couldn't reach its disk. On QEMU this can happen on a new machine's very first start: close QEMU completely and start it again (restarting from inside isn't enough). If it says so again, tell us, with your QEMU version.
- **"No bootable option" or a firmware screen instead of Freally OS**: QEMU's firmware sometimes misses an NVMe disk on a first start. Close QEMU and start it again.
- **Freally OS shows a screen with a short explanation and a code**: that's its crash screen. A photo of it is the most useful thing you can send.
