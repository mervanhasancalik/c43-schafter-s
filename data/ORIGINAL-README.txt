Mercedes-AMG C43 v1.14 (update from v1.13)
By Kagasaki

CHANGELOG
Updated near/mid/far LODs to address distant model glitches. No fresh in-game visual confirmation. C43 and FL5 share lighting data; remove conflicting versions first.

VERIFICATION
Payload SHA-256, compression, ranges and decompressed lengths verified. Check, Install, installed Check, repeat install, exact Uninstall restoration and corrupt input rejection passed on an isolated compact fixture with rebased offsets and archive length. Real offsets separately validated. No fresh in-game test performed.

UPGRADE
Close game and launchers. Back up your game file. Run the OLD version own 2-Uninstall.cmd first. Extract this ZIP into a NEW folder. Do not mix backups. Run 3-Check.cmd before 1-Install.cmd. Keep the generated backup and installer together to uninstall. Do not force unsupported builds or conflicting mods. ModsFolder remains experimental. GameFile recommended. No original game backup is included.

Original usage details and credits follow:
----------------------------------------------
Mercedes-AMG C43 -> Schafter S   v1.14 (ไทย / English)
GTA VI 1.0.2.1 : LoserWays / VODKA / LARP

=== ภาษาไทย ===
ม็อดนี้เปลี่ยนรถ Schafter S (ชื่อเสก: schafters) เป็น Mercedes-AMG C43

ถ้าลงรุ่นเก่ากว่า v1.13 ไว้ ให้ถอนด้วย 2-Uninstall.cmd ของรุ่นนั้นก่อน แล้วค่อยติดตั้งรุ่นนี้

วิธีติดตั้ง
1. แตกไฟล์ zip ก่อน อย่ารันจากในไฟล์ zip
2. ปิดเกมและ launcher
3. ดับเบิลคลิก 1-Install.cmd
4. เลือกตัวที่ใช้เล่น: LoserWays, VODKA หรือ LARP
5. เลือกแบบติดตั้ง
   [1] เขียนลงไฟล์เกม (แนะนำ)
       ลองในเกมแล้วบน LoserWays 1.5.0
       ติดตั้งครั้งเดียว ใช้ได้กับทุกตัวที่ชี้มาโฟลเดอร์เกมเดียวกัน
   [2] โฟลเดอร์ mods (ทดลอง ยังไม่เคยลองในเกม)
       ไม่แตะไฟล์เกม ใช้ตัวโหลด VODKA-CarPacks และมีผลเฉพาะตัวที่เลือก
       ถ้ารถไม่เปลี่ยน ดูไฟล์ mods\VODKA-CarPacks.log แล้วเปลี่ยนไปใช้แบบ [1]
6. เสกรถ schafters

ถอนม็อด: ปิดเกม ดับเบิลคลิก 2-Uninstall.cmd แล้วเลือกตัวเดิม
ดูสถานะ: 3-Check.cmd (ไม่แก้ไฟล์เกม)

สำคัญ
- แบบ [1] ห้ามลบไฟล์ c43-backup.dat ที่เกิดขึ้นหลังติดตั้ง เพราะต้องใช้ตอนถอนม็อด
- แบบ [1] ใช้ได้เฉพาะ levels.rpf ขนาด 76,155,065,056 ไบต์ ถ้าไม่ตรง สคริปต์จะหยุดโดยไม่แก้อะไร

ข้อจำกัด
- ชุดแต่งและลายรถขยับให้เข้ากับตัวถัง C43 แล้ว แต่ยังไม่ได้ลองในเกม
- ลายรถไม่ขึ้นบนหลังคาซันรูฟและกระจกมองข้าง
- ฝากระโปรงแต่งทุกแบบแสดงเป็นฝากระโปรง C43 เดิม และสปอยเลอร์โรงงาน (spoiler_01) กับกันชนออฟโรดไม่แสดง
- ล้อ พวงมาลัย และภาพบนจอเป็นของ Schafter
- รถ Schafter S ทุกคันในเมืองจะเปลี่ยนตามไปด้วย

=== English ===
Replaces the Schafter S (spawn name: schafters) with a Mercedes-AMG C43.

If an older version is installed, run its own 2-Uninstall.cmd first.

Install: unzip, close the game, run 1-Install.cmd, pick LoserWays, VODKA or LARP, then pick:
  [1] Into the game file (recommended). Previous version tested on LoserWays 1.5.0; this update not live-tested. One install serves
      every launcher that uses the same game folder.
  [2] Mods folder (experimental, not tested in game yet). Game files stay untouched; the loader
      VODKA-CarPacks swaps the car, only for the launcher you picked. If the car does not
      change, look at mods\VODKA-CarPacks.log and use [1] instead.
Remove: run 2-Uninstall.cmd and pick the same launcher.   Status: 3-Check.cmd.

Important
- For [1], keep c43-backup.dat, which is created on install. Uninstall needs it.
- [1] only works on a levels.rpf of exactly 76,155,065,056 bytes. Otherwise nothing is changed.

Known limits
- Tuning parts and liveries are refitted to the C43 body, but not all of it is tested in game yet.
- Liveries do not show on the sunroof and the mirrors.
- Every tuned bonnet shows as the standard C43 bonnet. The factory lip spoiler and the off-road bumper
  inserts do not show.
- Wheels, steering wheel and screen pictures are the Schafter's.
- Every Schafter S in the city changes too.

=== Credits ===
Ksgasaki

Third-party notices: THIRD-PARTY.txt

Not affiliated with Mercedes-Benz, Rockstar Games, LoserWays, VODKA or LARP.
