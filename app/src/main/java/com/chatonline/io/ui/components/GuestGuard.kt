package com.chatonline.io.ui.components

import android.content.Context
import android.widget.Toast
import com.chatonline.io.model.UserAccount
import com.chatonline.io.model.UserRole

const val GUEST_RESTRICTION_ALPHA = 0.42f
const val GUEST_RESTRICTION_MESSAGE = "Vui lòng đăng ký tài khoản mới được sử dụng tính năng này!"

fun UserAccount.isGuestAccount(): Boolean = role == UserRole.GUEST

fun showGuestRestrictionToast(context: Context) {
    Toast.makeText(context, GUEST_RESTRICTION_MESSAGE, Toast.LENGTH_SHORT).show()
}
