# The Freally OS system interface exception

**In plain words:** a program that runs on Freally OS belongs to its maker, under any licence they choose, closed
ones included, whether it was written for Freally OS or for Windows, macOS or Linux and runs through Freally OS's
layers. Freally OS itself stays under the GNU Affero General Public License, version 3 only, and nobody may close
it, or a changed version of it, without a commercial licence from its author.

Version 1.0, 2026-12-05. Copyright 2026 Mike, Havoc Software.

---

As an additional permission under section 7 of the GNU Affero General Public License, version 3 (the "AGPL"), the
copyright holder of Freally OS grants the following.

1. **Programs that run on Freally OS.** You may write, run, copy, distribute, sell and license any program (an
   "Application") that runs on Freally OS and uses it only through its System Interfaces, under terms of your
   choice, closed-source terms included. This holds even where the Application's use of the System Interfaces, or
   its linking with or loading of Freally OS libraries as described in 2(b), would otherwise make it a work based on
   Freally OS under the AGPL.

2. **The System Interfaces** are:
   1. the system calls of the Freally OS kernel (Freally Core);
   2. the interfaces that Freally OS's services, libraries and toolkit offer to programs, including the libraries an
      Application links with or loads, in the form they are distributed with Freally OS;
   3. the file formats and protocols that Freally OS documents for programs;
   4. the compatibility layers for programs written for other systems (Windows, macOS, Linux and any later one),
      and every interface they offer to those programs.

3. **What stays under the AGPL.** Freally OS itself (its bootloader, kernel, drivers, services, libraries,
   toolkit, compatibility layers, apps and tools) and every modified version of any of them remain under the AGPL,
   or a commercial licence from the copyright holder. This permission does not let anyone distribute Freally OS, or
   a modified version of it, under other terms. Copying Freally OS's code into an Application is not using it
   through its System Interfaces.

4. **Modified versions.** If you modify Freally OS, you may extend this exception to your version, but you are not
   obliged to. You may also remove it from copies you convey, as section 7 of the AGPL allows.

5. **Other people's parts.** This permission covers only the code whose copyright the copyright holder of Freally
   OS holds. Parts of Freally OS under other licences (`THIRD-PARTY-NOTICES.md`) keep their own terms.

6. **Which versions.** It applies to every version of Freally OS published under the AGPL or under the GNU General
   Public License, version 3, earlier ones included. (Versions published under the Apache License 2.0 already
   allowed this.)

7. **Nothing else changes.** The AGPL's terms are otherwise unchanged, and so is the commercial licence on
   request (freallyproducts@gmail.com). This exception grants no right to the Freally name, logo or icons
   (`TRADEMARKS.md`).

---

**SPDX:** `AGPL-3.0-only WITH AdditionRef-Freally-OS-system-interface-exception` (SPDX's form for an additional
permission that is not on its list). The source files' `SPDX-License-Identifier: AGPL-3.0-only` lines are covered by
this permission, which is granted for the whole project; the files are unchanged.

Modelled on the idea of Linux's own system-call note (`Linux-syscall-note`) and the runtime-library exceptions of
other free-software projects; written in its own words for Freally OS.
