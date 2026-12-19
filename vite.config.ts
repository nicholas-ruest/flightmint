import { defineConfig } from "vitest/config";
export default defineConfig({base:"./",server:{port:4173,strictPort:true},preview:{port:4173,strictPort:true},build:{target:"es2022"},test:{exclude:["tests/e2e/**","node_modules/**"]}});
