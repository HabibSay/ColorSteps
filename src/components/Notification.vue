<template>
    <div ref="wrapper" class="wrapper" :class="{hide: hide}">
        <div class="toast">
            <div class="content">
                <div :style="{background: iconColor}" class="icon"><HugeiconsIcon :icon="icons.check" :size="35" color="#ffffff" /></div>
                <div class="details">
                    <span>{{titleCode}}</span>
                    <p>Copié</p>
                </div>
            </div>
            <div @click="$refs.wrapper.classList.add('hide')" class="close-icon"><HugeiconsIcon :icon="icons.close" :size="40" color="currentColor" /></div>
            <div class="progress"></div>
        </div>
    </div>
</template>

<script>
import { HugeiconsIcon } from '@hugeicons/vue'
import { CheckmarkCircle02Icon, CancelSquareIcon } from '@hugeicons/core-free-icons'

export default {
    components: {
        HugeiconsIcon
    },
    data() {
        return {
            icons: { check: CheckmarkCircle02Icon, close: CancelSquareIcon }
        }
    },
    props: {
        titleCode: String,
        iconColor: String,
        hide: Boolean
    }
}
</script>

<style scoped>
.wrapper {
    position: absolute;
    left: 20px;
    top: 20px;
    animation: show_toast 1s ease forwards;
}

.wrapper.hide {
    animation: hide_toast 1s ease forwards;
}

.progress {
    width: 100%;
    height: 5px;
    border-radius: 20px;
    background: #2ecc71;
    position: absolute;
    bottom: 0;
    left: 0;
    border-radius: 10px;
    transform-origin: left center;
}
.progress.hide {
    animation: count calc(5 * 1s) linear forwards;
}

@keyframes count {
    to {
        transform: scaleX(0);
    }
}

@keyframes show_toast {
    0% {
        transform: translateX(-100%);
    }
    40% {
        transform: translateX(10%);
    }
    80%, 100% {
        transform: translateX(0px);
    }
}

@keyframes hide_toast {
    0% {
        transform: translateX(5px);
    }
    40% {
        transform: translateX(10%);
    }
    80%, 100% {
        transform: translateX(-120%);
    }
}

.wrapper .toast {
    background: #fff;
    padding: 10px 10px 15px 10px;
    border-radius: 10px;
    position: relative;
    width: 250px;
    display: flex;
    border-left: 5px solid #2ecc71;
    align-items: center;
    justify-content: space-between;
    box-shadow: 1px 7px 14px -5px rgba(0,0,0,0.15);
    flex-wrap: wrap;
}

.toast .content {
    display: flex;
    align-items: center;
}

.toast .content .icon {
    height: 50px;
    width: 50px;
    border-radius: 50%;
    display: flex;
    align-items: center;
    justify-content: center;
}


.toast .content .details {
    margin-left: 15px;
}

.content .details span {
    color: black;
    font-size: 15pt;
}

.content .details p {
    color: #878787;
    margin: 0;
    text-transform: capitalize;
    font-size: 12pt;
}

.toast .close-icon {
    width: 40px;
    height: 40px;
    cursor: pointer;
}
</style>