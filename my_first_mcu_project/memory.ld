ENTRY(reset_handler)


MEMORY
{ 
    FLASH (rx)          : ORIGIN = 0x08000000, LENGTH = 32K
    SRAM  (rwx)         : ORIGIN = 0x20000000, LENGTH = 6K
}


_start_of_stack = ORIGIN(SRAM) + LENGTH(SRAM);
_min_stack_size = 0x400;
_min_heap_size  = 0x400;

/* SECTIONS */
/* SECTIONS is a command in a linker script specifies where each section*/ 
/* (e.g., text, .bss,.data) are placed in the memory.*/

SECTIONS
{

    .text   :
    {
            /* here you should collect all executable code */
            . = ORIGIN(FLASH);
            LONG(_start_of_stack);
            KEEP(*(.isr_vector));
            *(.text)
            *(.text.*)
            . = ALIGN(4);
    } > FLASH

    /*Constant data is go into the FLASH */
    .rodata :
    {
            . = ALIGN(4);
            *(.rodata)
            *(.rodata.*)
            . = ALIGN(4); 
    } > FLASH 

    /* Initialized data will be in FLASH and it will be also in the RAM during runtime */
    .data   :
    {   
            _sidata = LOADADDR(.data);
            . = ALIGN(4);
            _sdata = .; // start of the data section in VMA(SRAM)
            *(.data)
            *(.data.*)
            . = ALIGN(4);
            _edata = .;

    } > SRAM AT> FLASH


    .bss    :
    {
            . = ALIGN(4);
            _sbss = .;
            *(.bss)
            *(.bss.*)
            . = ALIGN(4); 
            _ebss = .;
    } > SRAM

    .ram_usage_check :
   {
      . = ALIGN(8);
      . = . + _min_stack_size;
      . = . + _min_heap_size;
      . = ALIGN(8);
   } > SRAM

}

/*This file is provide using the tool svd-vector-gen*/
INCLUDE "device_STM32C011.x"