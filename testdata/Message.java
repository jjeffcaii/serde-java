package com.example;

import java.io.Serializable;
import java.util.Date;

public class Message implements Serializable {

  private static final long serialVersionUID = -4356186667466042836L;

  private long id;
  private String text;
  private Date createdAt;
  private Player sender;
  private Player receiver;

  public long getId() {
	return id;
  }

  public void setId(long id) {
	this.id = id;
  }

  public String getText() {
	return text;
  }

  public void setText(String text) {
	this.text = text;
  }

  public Date getCreatedAt() {
	return createdAt;
  }

  public void setCreatedAt(Date createdAt) {
	this.createdAt = createdAt;
  }

  public Player getSender() {
	return sender;
  }

  public void setSender(Player sender) {
	this.sender = sender;
  }

  public Player getReceiver() {
	return receiver;
  }

  public void setReceiver(Player receiver) {
	this.receiver = receiver;
  }
}
