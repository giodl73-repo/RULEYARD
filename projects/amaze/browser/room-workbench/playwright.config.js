import {defineConfig}from '@playwright/test';
export default defineConfig({testDir:'tests',workers:1,timeout:120000,use:{headless:true,trace:'retain-on-failure'},webServer:process.env.AMAZE_URL?undefined:{command:`python -m http.server 49308 --directory "${process.env.AMAZE_SITE_DIR??'../../target/room-preview'}" --bind 127.0.0.1`,url:'http://127.0.0.1:49308/AMAZE/',reuseExistingServer:false}});
