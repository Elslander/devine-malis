<script lang="ts">
  import { invoke } from "@tauri-apps/api/core";
  
  let message = $state("")
  let res = $state("");
  
  const handleFormSubmit = async (e: SubmitEvent) => {
    e.preventDefault();

    console.log(message);

    res = await invoke('ask_malis', {message: message});
    speak(res);
    console.log(res);
  }

  const speak = (text: string) => {
    const voice = new SpeechSynthesisUtterance(text);
    // speechSynthesis.speak(voice);
    invoke('speak_text', { text: text });
  }
</script>

<main class="container">
  
</main>
  <form action="" onsubmit={(e) => handleFormSubmit(e)}>
    <textarea placeholder="message here" bind:value={message}></textarea>
    <input type="submit" value="send">
  </form>
  <p>{res}</p>
<style>

</style>
