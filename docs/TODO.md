# Cheip OS: what's next

Order = priority. Updated with every release (last: 0.6.26).

## 1. Lumia 735 hardware
- [ ] Modem: decrypt the Windows modem image (per-segment IVs), boot it, then SIM, SMS, calls, mobile data, GPS. Cheip OS side ready: SIM PIN screen, Phone, Messages, call audio (`kernel/q6voice`), APN, Location tile
- [ ] Display driver: MDP5 + DSI with the 735 panel, so the screen really turns off (the main battery drain at night) and brightness is real
- [ ] Deep sleep: cpuidle with power collapse, then suspend with wake on power key, calls and alarms. Goal: less drain than Windows 10 Mobile
- [ ] Camera: CAMSS for msm8226 and the two sensors (models from the Windows driver files)
- [ ] NFC: PN547 on I2C5 (data in CONTRIBUTING.md)
- [x] Sound: speaker, earpiece, headphones
- [x] Wi-Fi power save with the screen off

## 2. Sounds (0.6.27)
- [ ] New system sounds: ringtones, notifications, alarms, more choice for each
- [ ] Charger plugged in and unplugged sounds, low battery
- [ ] Alarm sounds that actually ring through the speaker

## 3. Apps
- [ ] Android and Linux apps: finish testing on the phone
- [ ] Telegram client (TDLib, own api_id)
- [ ] WhatsApp and Reddit as Cheip apps over their web versions
- [ ] Signal client (linked device)

## 4. Devices
- [ ] Lumia 830, 640 and 640 XL (same chip family): see docs/PORTING.md
- [ ] Release matrix over `devices/` (docs/OTA.md)

## 5. Site and shop
- [ ] New site design
- [ ] Real photos of the 735 for the shop
