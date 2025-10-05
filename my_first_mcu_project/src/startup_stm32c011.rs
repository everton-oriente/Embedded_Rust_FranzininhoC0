// startup_stm32c011.rs


// 1 Define the vector table for the microcontroller
// These part below is also provided by the tool svd-vector-gen, you just need the file .svd about your microcontroller
#[unsafe(no_mangle)]
extern "C" fn HardFault_Handler() { loop {} }
#[unsafe(no_mangle)]
extern "C" fn NMI_Handler() { loop {} }
#[unsafe(no_mangle)]
extern "C" fn Reset_Handler() { loop {} }
#[unsafe(no_mangle)]
extern "C" fn Default_Handler() { loop {} }

unsafe extern "C" {
    fn PendSV_Handler();
    fn SVCall_Handler();
    fn SysTick_Handler();
    fn ADC_Handler();
    fn DMA1_Channel1_Handler();
    fn DMA1_Channel2_3_Handler();
    fn DMAMUX_DMA1_Channel4_5_Handler();
    fn EXTI0_1_Handler();
    fn EXTI2_3_Handler();
    fn EXTI4_15_Handler();
    fn FLASH_Handler();
    fn I2C1_Handler();
    fn PVM_Handler();
    fn RCC_Handler();
    fn RTC_Handler();
    fn SPI1_Handler();
    fn TIM14_Handler();
    fn TIM16_Handler();
    fn TIM17_Handler();
    fn TIM1_BRK_UP_TRG_COM_Handler();
    fn TIM1_CC_Handler();
    fn TIM3_Handler();
    fn USART1_Handler();
    fn USART2_Handler();
    fn WWDG_Handler();
}

#[used]
#[unsafe(link_section = ".isr_vector")]
static VECTOR_TABLE: [Option<unsafe extern "C" fn()>; 44] = [
    Some(Reset_Handler),
    Some(NMI_Handler),
    Some(HardFault_Handler),
    None,
    None,
    None,
    None,
    None,
    None,
    None,
    Some(SVCall_Handler),
    None,
    None,
    Some(PendSV_Handler),
    Some(SysTick_Handler),
    Some(WWDG_Handler),
    Some(PVM_Handler),
    Some(RTC_Handler),
    Some(FLASH_Handler),
    Some(RCC_Handler),
    Some(EXTI0_1_Handler),
    Some(EXTI2_3_Handler),
    Some(EXTI4_15_Handler),
    None,
    Some(DMA1_Channel1_Handler),
    Some(DMA1_Channel2_3_Handler),
    Some(DMAMUX_DMA1_Channel4_5_Handler),
    Some(ADC_Handler),
    Some(TIM1_BRK_UP_TRG_COM_Handler),
    Some(TIM1_CC_Handler),
    None,
    Some(TIM3_Handler),
    None,
    None,
    Some(TIM14_Handler),
    None,
    Some(TIM16_Handler),
    Some(TIM17_Handler),
    Some(I2C1_Handler),
    None,
    Some(SPI1_Handler),
    None,
    Some(USART1_Handler),
    Some(USART2_Handler),
];
// These part above is also provided by the tool svd-vector-gen, you just need the file .svd about your microcontroller
unsafe extern "C" {
    unsafe static mut _sbss: u32;   /* Start of .bss in RAM */
    unsafe static mut _ebss: u32;   /* End of .bss in RAM */
    unsafe static mut _sidata: u32; /* Start of data section in FLASH */
    unsafe static mut _sdata: u32;  /* Start of .data in RAM */
    unsafe static mut _edata: u32;  /* End of .data in RAM */    
}
// 2 Define the reset handler 
#[unsafe(no_mangle)]    
extern "C" fn reset_handler() {
    //1 copy.data section from flash to RAM
    
        let mut src_in_flash =  core::ptr::addr_of!(_sidata) as *const u32 ;
        let mut dest_in_ram = core::ptr::addr_of_mut!(_sdata) as *mut u32 ;
        let end_in_ram = core::ptr::addr_of_mut!(_edata) as *mut u32 ;
        //copy data from flash to RAM
        while dest_in_ram < end_in_ram {
            unsafe {
                *dest_in_ram = *src_in_flash;
                dest_in_ram = dest_in_ram.add(1);
                src_in_flash = src_in_flash.add(1);

            }
        }
    //2 zero .bss section in RAM

    let mut bss_start = core::ptr::addr_of_mut!(_sbss) as *mut u32 ;
    let bss_end = core::ptr::addr_of_mut!(_ebss) as *mut u32 ;

    while bss_start < bss_end {
        unsafe {
            *bss_start = 0;
            bss_start = bss_start.add(1);
        }
    }    
    //3 call main function
    crate::main();
}   
// 3 Define the exception handlers