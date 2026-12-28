<script lang="ts">
  // A picture as its own backdrop: enlarged, blurred and darkened until text
  // reads over it, whatever its colours. Fills the positioned box it is put
  // in, which clips it. Shared by the sheet's scene (REFONTE§7.2) and the
  // session column in a low window (SESSION§1); each sets the four variables
  // below to its own size — a blur is in pixels, and the column's box is a
  // tenth of the scene's.
  let { src }: { src: string } = $props();
</script>

<img {src} alt="" />

<style>
  img {
    position: absolute;
    inset: 0;
    width: 100%;
    height: 100%;
    object-fit: cover;
    /* The blur fades the picture's edges towards transparency: enlarging it
       pushes that fringe outside the box. */
    transform: scale(var(--backdrop-grow, 1.2));
    filter: blur(var(--backdrop-blur, 48px)) brightness(var(--backdrop-dim, 0.42))
      saturate(var(--backdrop-saturate, 1.25));
    transition: filter 0.13s;
    pointer-events: none;
  }
</style>
