package com.example;

import java.io.Serializable;

public class Player implements Serializable {

  private static final long serialVersionUID = -1084286067797892277L;

  private long id;
  private String name;

  public long getId() {
	return id;
  }

  public void setId(long id) {
	this.id = id;
  }

  public String getName() {
	return name;
  }

  public void setName(String name) {
	this.name = name;
  }
}
