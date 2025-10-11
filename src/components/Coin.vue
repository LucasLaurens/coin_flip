<template>
    <div class="wrapper">
        <div class="container">
            <div :class="['coin euro', { flip: flipping, frontFace: !face, backFace: face }]">
                <div class="face front">
                    <div class="symbol">€P</div>
                    <div class="circle"></div>
                </div>
                <div class="face back">
                    <div class="symbol">€F</div>
                    <div class="circle"></div>
                </div>
                <figure class="side"></figure>
                <figure class="side"></figure>
                <figure class="side"></figure>
                <figure class="side"></figure>
                <figure class="side"></figure>
                <figure class="side"></figure>
                <figure class="side"></figure>
                <figure class="side"></figure>
                <figure class="side"></figure>
                <figure class="side"></figure>
                <figure class="side"></figure>
                <figure class="side"></figure>
                <figure class="side"></figure>
                <figure class="side"></figure>
                <figure class="side"></figure>
                <figure class="side"></figure>
                <figure class="side"></figure>
                <figure class="side"></figure>
                <figure class="side"></figure>
                <figure class="side"></figure>
            </div>
          </div>
    </div>
</template>

<script setup lang="ts">
const { face = 0, flipping = false } = defineProps<{
  face: number,
  flipping: boolean
}>()
</script>

<style scoped>
*,
*:after,
*:before {
  padding: 0;
  margin: 0;
  box-sizing: border-box;
}

.euro {
  --face: #0066ff;
  --sign: #c49a44;
  --circle: #c49a44;
  --side: #dbb765;
  --slide: #c49a44;
}

.wrapper {
  width: 100%;
  height: 100%;
  display: flex;
  flex-wrap: wrap;
  justify-content: center;
  align-items: center;
  overflow: hidden;
}

.container {
  width: 10em;
  height: 10em;
  position: relative;
  margin: 2em;
  transform: translateZ(-0.4em);
}

.coin {
  width: 10em;
  height: 10em;
  top: 0;
  left: 0;
  position: absolute;
  transform-style: preserve-3d;
}

.face {
  border-radius: 5em;
  position: absolute;
  left: 0;
  top: 0;
  width: 10em;
  height: 10em;
  -webkit-backface-visibility: hidden;
          backface-visibility: hidden;
  background: var(--face);
}

.front {
  transform: translate3d(0, 0, 0.4em) rotateY(0);
}
.back {
  transform: rotateY(180deg) translate3d(0, 0, 0.4em);
}
.coin.frontFace {
  transform: rotateY(0deg);
}
.coin.backFace {
  transform: rotateY(180deg);
}

.symbol {
  position: absolute;
  color: var(--sign);
  top: 50%;
  left: 50%;
  transform: translate(-50%, -50%);
  font-size: 5em;
}

.euro .symbol {
  padding-right: 0.1em;
}

.circle {
  border-radius: 5em;
  border: 0.35em dashed var(--circle);
  width: 8em;
  height: 8em;
  transform: translate(-50%, -50%);
  position: absolute;
  left: 50%;
  top: 50%;
}

.side {
  width: 0.8em;
  height: 1.61em;
  background: var(--side);
  position: absolute;
  left: 50%;
  top: 50%;
  -webkit-backface-visibility: hidden;
          backface-visibility: hidden;
  border-top: 0.2em solid var(--slide);
  border-bottom: 0.2em solid var(--slide);
  border: 1px solid #000000;
}

figure:nth-of-type(1) {
  transform: translate3d(-50%, -50%, 0) rotateY(90deg) rotateX(0deg) translateZ(4.9em);
}

figure:nth-of-type(2) {
  transform: translate3d(-50%, -50%, 0) rotateY(90deg) rotateX(18deg) translateZ(4.9em);
}

figure:nth-of-type(3) {
  transform: translate3d(-50%, -50%, 0) rotateY(90deg) rotateX(36deg) translateZ(4.9em);
}

figure:nth-of-type(4) {
  transform: translate3d(-50%, -50%, 0) rotateY(90deg) rotateX(54deg) translateZ(4.9em);
}

figure:nth-of-type(5) {
  transform: translate3d(-50%, -50%, 0) rotateY(90deg) rotateX(72deg) translateZ(4.9em);
}

figure:nth-of-type(6) {
  transform: translate3d(-50%, -50%, 0) rotateY(90deg) rotateX(90deg) translateZ(4.9em);
}

figure:nth-of-type(7) {
  transform: translate3d(-50%, -50%, 0) rotateY(90deg) rotateX(108deg) translateZ(4.9em);
}

figure:nth-of-type(8) {
  transform: translate3d(-50%, -50%, 0) rotateY(90deg) rotateX(126deg) translateZ(4.9em);
}

figure:nth-of-type(9) {
  transform: translate3d(-50%, -50%, 0) rotateY(90deg) rotateX(144deg) translateZ(4.9em);
}

figure:nth-of-type(10) {
  transform: translate3d(-50%, -50%, 0) rotateY(90deg) rotateX(162deg) translateZ(4.9em);
}

figure:nth-of-type(11) {
  transform: translate3d(-50%, -50%, 0) rotateY(90deg) rotateX(180deg) translateZ(4.9em);
}

figure:nth-of-type(12) {
  transform: translate3d(-50%, -50%, 0) rotateY(90deg) rotateX(198deg) translateZ(4.9em);
}

figure:nth-of-type(13) {
  transform: translate3d(-50%, -50%, 0) rotateY(90deg) rotateX(216deg) translateZ(4.9em);
}

figure:nth-of-type(14) {
  transform: translate3d(-50%, -50%, 0) rotateY(90deg) rotateX(234deg) translateZ(4.9em);
}

figure:nth-of-type(15) {
  transform: translate3d(-50%, -50%, 0) rotateY(90deg) rotateX(252deg) translateZ(4.9em);
}

figure:nth-of-type(16) {
  transform: translate3d(-50%, -50%, 0) rotateY(90deg) rotateX(270deg) translateZ(4.9em);
}

figure:nth-of-type(17) {
  transform: translate3d(-50%, -50%, 0) rotateY(90deg) rotateX(288deg) translateZ(4.9em);
}

figure:nth-of-type(18) {
  transform: translate3d(-50%, -50%, 0) rotateY(90deg) rotateX(306deg) translateZ(4.9em);
}

figure:nth-of-type(19) {
  transform: translate3d(-50%, -50%, 0) rotateY(90deg) rotateX(324deg) translateZ(4.9em);
}

figure:nth-of-type(20) {
  transform: translate3d(-50%, -50%, 0) rotateY(90deg) rotateX(342deg) translateZ(4.9em);
}

.flip {
  animation: spinEuro 2s linear infinite;
}

@keyframes spinEuro {
  0% {
    transform: rotateX(0deg) rotateY(0deg) rotateZ(0deg);
  }
  100% {
    transform: rotateX(1440deg) rotateY(1000deg) rotateZ(720deg);
  }
}
</style>