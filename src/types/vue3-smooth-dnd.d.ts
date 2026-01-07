declare module 'vue3-smooth-dnd' {
  import { DefineComponent } from 'vue'

  export interface DropResult<T = any> {
    removedIndex: number | null
    addedIndex: number | null
    payload?: T
    element?: HTMLElement
  }

  export const Container: DefineComponent<any, any, any>
  export const Draggable: DefineComponent<any, any, any>
}
