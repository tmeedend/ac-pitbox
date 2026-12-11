<script lang="ts">
  // The mark of a start in the game (CHAMP§14.4): a rosso point that beats,
  // the same on the season's card, the weekend strip and the action bar.
</script>

<i class="live" aria-hidden="true"></i>

<style>
  .live {
    display: inline-block;
    width: 7px;
    height: 7px;
    border-radius: 50%;
    background: var(--rosso);
    vertical-align: middle;
    animation: beat 1.4s ease-in-out infinite;
  }
  @keyframes beat {
    50% {
      opacity: 0.35;
    }
  }
  @media (prefers-reduced-motion: reduce) {
    .live {
      animation: none;
    }
  }
</style>
