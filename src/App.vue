<script setup lang="ts">
import { ref } from 'vue'
import { invoke } from '@tauri-apps/api/core';
import Coin from './components/Coin.vue';

const flipping = ref<boolean>(false)
const face = ref<number>(0)

async function handle() {
  flipping.value = true;
  const result = await invoke("flip") as number;

  setTimeout(function () {
    face.value = result;
    flipping.value = false
  }, 1000)
}
</script>

<template>
  <main class="container">
    <h1>Double Face</h1>
    <h2>La pièce ne ment jamais</h2>

    <button @click="handle">
      <div class="full-box">
        <Coin :face="face" :flipping="flipping" />
      </div>
    </button>


  </main>
</template>

<style>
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

.full-box {
  height: 100%;
  width: 100%;
}

button {
  border: none;
  padding: 0.5rem 1rem;
  font-size: 1rem;
  border-radius: 0.5rem;
  cursor: pointer;
  background-color: transparent;
  height: 15em;
  width: 100%;
}

button:focus {
  outline: none;
}
</style>
