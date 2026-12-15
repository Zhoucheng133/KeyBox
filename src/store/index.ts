import { defineStore } from "pinia";
import { ref } from "vue";

export default defineStore("main", ()=>{
  let dbPath = ref("");

  return {
    dbPath
  }
})
