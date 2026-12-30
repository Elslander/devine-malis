<script lang="ts">
  import { invoke } from "@tauri-apps/api/core";
  
  let message = $state("")
  let res = $state("");
  
  const handleFormSubmit = async (e: SubmitEvent) => {
    e.preventDefault();

    console.log(message);

    res = await invoke('ask_malis', {message: message});
    console.log(res);
  }
</script>

<main class="container">
  
</main>
  <form action="" onsubmit={(e) => handleFormSubmit(e)}>
    <input type="text" placeholder="message here" bind:value={message} />
    <input type="submit" value="send">
  </form>
  <p>{res}</p>
<style>

</style>
