<script setup lang="ts">
import { ref } from 'vue'
import { invoke } from '@tauri-apps/api/core';

const flipping = ref(false)
const coin = ref<number>(0)

async function handle() {
  flipping.value = true;
  const result = await invoke("flip") as number;

  setTimeout(function () {
    coin.value = result;
    flipping.value = false
  }, 500)
}
</script>

<template>
  <main class="container">
    <h1>Double Face</h1>
    <h2>La pièce ne ment jamais</h2>

    <button @click="handle">
      <div :class="[flipping ? 'flip' : '', 'coin']">
        <p>{{coin ? 'Pile' : 'Face'}}</p>
      </div>
    </button>
  </main>
</template>

<style scoped>
* {
  -webkit-tap-highlight-color: transparent;
}

html, body {
  font-family: monospace;
}

h1, h2, .coin {
  color: #808080
}

.container {
  height: 100vh !important;
  display: flex;
  flex-direction: column;
  align-items: center;
  justify-content: center;
  gap: 2rem;
}

.coin {
  width: 150px;
  height: 150px;
  border-radius: 50%;
  display: flex;
  align-items: center;
  justify-content: center;
  font-weight: bold;
  font-size: 2rem;
  transition: transform 1.5s ease;
  background: radial-gradient(circle at 30% 30%, #f0f0f0, #b0b0b0 60%, #808080 100%);
  border: 4px solid #d0d0d0;
  box-shadow: 0 4px 8px rgba(0,0,0,0.5), inset 0 4px 6px rgba(255,255,255,0.3);
  text-shadow: 1px 1px 2px rgba(255,255,255,0.6);
}

.coin.flip {
  transform: rotateX(1440deg);
}

button {
  border: none;
  padding: 0.5rem 1rem;
  font-size: 1rem;
  border-radius: 0.5rem;
  cursor: pointer;
  transition: all 0.2s;
  background-color: transparent;
}

button:focus {
  outline: none;
}
</style>
